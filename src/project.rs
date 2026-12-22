//! Resolve logical module paths with a caller-supplied loader. The CLI handles
//! disk paths and manifests. File indices follow first discovery order.
use crate::{
    ast::{Module, Name},
    lex, parse, stdlib, Pos, Result,
};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(PartialEq, Eq)]
struct Declaration {
    internal: Arc<str>,
    public: bool,
}

#[derive(Default, PartialEq, Eq)]
struct Scope {
    names: HashMap<Arc<str>, Declaration>,
    // 0.2 imports open public names. An explicit alias only binds the namespace.
    modules: HashMap<String, usize>,
    open: Vec<usize>,
    standard: HashMap<String, String>,
}
#[derive(PartialEq, Eq)]
struct Owner {
    file: usize,
    public: bool,
    function: Option<usize>,
}
#[derive(Default, PartialEq, Eq)]
pub(crate) struct Access {
    // Intern each spelling once per project. Both scope keys (including
    // homonyms in other modules) and resolved names share these strings.
    owners: HashMap<Arc<str>, Owner>,
    scopes: Vec<Scope>,
}
fn private(at: Pos, name: &str) -> crate::Diagnostic {
    at.error(
        "E082",
        format!("'{name}' needs a direct import and a pub declaration. Check the module alias"),
    )
}
impl Access {
    // A public signature can flow through re-exported types. Walk reverse
    // import edges to a fixed point before deciding which bodies to skip.
    pub(crate) fn invalidate_importers(&self, dirty: &mut [bool]) {
        let mut reverse = vec![vec![]; self.scopes.len()];
        let mut work = vec![];
        for (i, scope) in self.scopes.iter().enumerate() {
            if dirty[i] {
                work.push(i)
            }
            for &target in scope.modules.values() {
                reverse[target].push(i);
            }
        }
        while let Some(id) = work.pop() {
            for &caller in &reverse[id] {
                if !dirty[caller] {
                    dirty[caller] = true;
                    work.push(caller)
                }
            }
        }
    }
    pub(crate) fn function(&self, symbol: &str) -> Option<usize> {
        self.owners.get(symbol)?.function
    }

    pub fn declares(&self, name: &str) -> bool {
        self.owners.contains_key(name)
    }

    // Use resolved module names, including aliases in transitive imports.
    pub fn imports_standard(&self, module: &str) -> bool {
        self.scopes
            .iter()
            .any(|scope| scope.standard.values().any(|m| m == module))
    }

    pub fn module(&self, at: Pos, alias: &str) -> Option<usize> {
        self.scopes[at.file].modules.get(alias).copied()
    }

    // Only explicitly opened enums contribute unqualified constructors.
    pub fn open_enum(&self, at: Pos, symbol: &str) -> bool {
        let Some(&Owner { file: owner, .. }) = self.owners.get(symbol) else {
            return symbol != "Json";
        };
        at.file == owner
            || (self.scopes[at.file].open.contains(&owner) && self.check(at, symbol).is_ok())
    }

    pub fn standard(&self, at: Pos, name: &str) -> Option<String> {
        let (prefix, member) = name.split_once("::")?;
        let module = self.scopes[at.file].standard.get(prefix)?;
        Some(format!("{module}::{member}"))
    }

    /// Resolve a source spelling. Internal symbols are never a second way to
    /// reach a declaration through the source language.
    pub fn resolve(&self, at: Pos, name: &str) -> Result<String> {
        let local = &self.scopes[at.file];
        if let Some((prefix, member)) = name.split_once("::") {
            if let Some(&id) = local.modules.get(prefix) {
                let scope = &self.scopes[id];
                if !member.contains("::") {
                    if let Some(decl) = scope.names.get(member).filter(|d| d.public) {
                        return Ok(decl.internal.to_string());
                    }
                    return Err(private(at, name));
                }
            }
            // Check the owner of a variant separately from the variant tag.
            return Ok(name.into());
        }
        if let Some(symbol) = local.names.get(name) {
            return Ok(symbol.internal.to_string());
        }
        let mut matches = local
            .open
            .iter()
            .filter_map(|&i| self.scopes[i].names.get(name))
            .filter(|decl| decl.public);
        if let Some(decl) = matches.next() {
            if matches.next().is_some() {
                return Err(at.error("E083", format!("ambiguous '{name}'. Use a module alias")));
            }
            return Ok(decl.internal.to_string());
        }
        if self.owners.contains_key(name) {
            return Err(private(at, name));
        }
        Ok(name.into())
    }
    /// A field or a pattern consists of an already resolved type and a member.
    pub fn check(&self, at: Pos, name: &str) -> Result<()> {
        if let Some(&Owner {
            file: owner,
            public,
            ..
        }) = self.owners.get(name)
        {
            let here = &self.scopes[at.file];
            if at.file != owner && (!public || !here.modules.values().any(|i| *i == owner)) {
                return Err(private(at, name));
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Project {
    packages: HashSet<String>,
    files: HashMap<String, usize>,
    active: HashSet<usize>,
    merged: Module,
    access: Access,
}
type Loader<'a> = dyn FnMut(&str) -> std::result::Result<String, String> + 'a;

type Reader<'a> = dyn FnMut(usize, &str, Pos) -> Result<Module> + 'a;

pub(crate) fn collect(
    root: &str,
    source: &str,
    packages: &[String],
    load: &mut Loader<'_>,
) -> Result<(Module, Access)> {
    collect_with(root, packages, &mut |id, key, at| {
        let imported;
        let text = if id == 0 {
            source
        } else {
            imported = load(key)
                .map_err(|msg| at.error("E080", format!("cannot import '{key}': {msg}")))?;
            &imported
        };
        parse::module(lex::tokens(text, id)?)
    })
}

pub(crate) fn collect_with(
    root: &str,
    packages: &[String],
    read: &mut Reader<'_>,
) -> Result<(Module, Access)> {
    let mut p = Project {
        packages: packages.iter().cloned().collect(),
        ..Project::default()
    };
    p.files.insert(root.into(), 0);
    p.visit(0, root, Pos::default(), read)?;
    Ok((p.merged, p.access))
}

impl Project {
    fn visit(&mut self, id: usize, path: &str, at: Pos, read: &mut Reader<'_>) -> Result<()> {
        self.active.insert(id);
        let mut m = read(id, path, at)?;
        let mut scope = Scope::default();
        scope.names.reserve(m.data.len() + m.functions.len());
        self.access.owners.reserve(m.data.len() + m.functions.len());
        let mut prefix = None;
        for (n, public) in m
            .data
            .iter_mut()
            .map(|d| (&mut d.name, d.exported))
            .chain(m.functions.iter_mut().map(|f| (&mut f.name, f.exported)))
        {
            if n.text.starts_with("__kg_mod_") {
                return Err(n.at.error(
                    "E020",
                    format!("duplicate or reserved declaration '{}'", n.text),
                ));
            }
            if n.text == "main" && id != 0 {
                return Err(n.at.error("E024", "main belongs in the root"));
            }
            let existing = self
                .access
                .owners
                .get_key_value(n.text.as_str())
                .map(|(s, _)| s);
            let spelling = existing
                .cloned()
                .unwrap_or_else(|| Arc::from(n.text.as_str()));
            let slot = match scope.names.entry(spelling.clone()) {
                std::collections::hash_map::Entry::Occupied(_) => {
                    return Err(n.at.error(
                        "E020",
                        format!("duplicate or reserved declaration '{}'", n.text),
                    ));
                }
                std::collections::hash_map::Entry::Vacant(slot) => slot,
            };
            let internal = if existing.is_some() {
                let prefix = prefix.get_or_insert_with(|| format!("__kg_mod_{id}_"));
                let mut internal = String::with_capacity(prefix.len() + n.text.len());
                internal.push_str(prefix);
                internal.push_str(&n.text);
                n.text = internal;
                Arc::from(n.text.as_str())
            } else {
                spelling
            };
            self.access.owners.insert(
                internal.clone(),
                Owner {
                    file: id,
                    public,
                    function: None,
                },
            );
            slot.insert(Declaration { internal, public });
        }
        self.access.scopes.push(scope);
        let mut seen = HashSet::new();
        for import in m.imports {
            let Name { text, at } = import.path;
            let short = text.rsplit("::").next().unwrap();
            let package = self.packages.contains(&text);
            let open = !package && import.alias.is_none() && !text.contains("::");
            let alias = import.alias.map_or_else(|| short.to_owned(), |n| n.text);
            let here = &self.access.scopes[id];
            if here.modules.contains_key(&alias)
                || here.standard.contains_key(&alias)
                || here.names.contains_key(alias.as_str())
            {
                return Err(at.error("E080", format!("duplicate import or namespace '{alias}'")));
            }
            if let Some(module) = text.strip_prefix("std::") {
                if !stdlib::MODULES.contains(&module) {
                    return Err(at.error("E080", format!("unknown standard module '{text}'")));
                }
                if !seen.insert(text.clone()) {
                    return Err(at.error("E080", "duplicate import"));
                }
                self.access.scopes[id].standard.insert(alias, module.into());
                continue;
            }
            let key = match path.rsplit_once("::") {
                _ if package => format!("{text}::lib"),
                Some((parent, _)) if !text.contains("::") => format!("{parent}::{text}"),
                _ => text,
            };
            if !seen.insert(key.clone()) {
                return Err(at.error("E080", "duplicate import"));
            }
            if self.active.len() > 48 {
                return Err(at.error("E080", "import depth exceeded"));
            }
            let dep = if let Some(&other) = self.files.get(&key) {
                if self.active.contains(&other) {
                    return Err(at.error("E081", format!("cyclic import of '{key}'")));
                }
                other
            } else {
                let other = self.files.len();
                self.files.insert(key.clone(), other);
                self.visit(other, &key, at, read)?;
                other
            };
            let here = &mut self.access.scopes[id];
            here.modules.insert(alias, dep);
            if open {
                here.open.push(dep)
            }
        }
        self.merged.data.append(&mut m.data);
        // Signatures follow the merged postorder, independently of file IDs.
        for (offset, f) in m.functions.iter().enumerate() {
            self.access
                .owners
                .get_mut(f.name.text.as_str())
                .unwrap()
                .function = Some(self.merged.functions.len() + offset);
        }
        self.merged.functions.append(&mut m.functions);
        if id != 0 {
            for (name, _) in &mut m.tests {
                name.text = format!("{path}::{}", name.text);
            }
        }
        self.merged.tests.append(&mut m.tests);
        self.active.remove(&id);
        Ok(())
    }
}

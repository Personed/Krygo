//! Resolve a project from a caller-supplied, sibling-only source loader.
//! Every import is parsed once. File indices follow first discovery order.
use crate::{
    ast::{Module, Name},
    lex, parse, Pos, Result,
};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(crate) struct Access {
    owners: HashMap<String, usize>,
    exports: HashSet<(usize, String)>,
    imports: Vec<Vec<usize>>,
}
impl Access {
    pub fn check(&self, at: Pos, name: &str) -> Result<()> {
        if let Some(&owner) = self.owners.get(name) {
            if at.file != owner
                && (!self.imports[at.file].contains(&owner)
                    || !self.exports.contains(&(owner, name.into())))
            {
                return Err(at.error(
                    "E082",
                    format!("'{name}' needs a direct import and a pub declaration"),
                ));
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Project {
    files: HashMap<String, usize>,
    active: HashSet<usize>,
    merged: Module,
    access: Access,
}
type Loader<'a> = dyn FnMut(&str) -> std::result::Result<String, String> + 'a;

pub(crate) fn collect(root: &str, source: &str, load: &mut Loader<'_>) -> Result<(Module, Access)> {
    let mut p = Project::default();
    p.files.insert(root.into(), 0);
    p.visit(0, source, load)?;
    Ok((p.merged, p.access))
}

impl Project {
    fn visit(&mut self, id: usize, text: &str, load: &mut Loader<'_>) -> Result<()> {
        self.active.insert(id);
        self.access.imports.push(vec![]);
        let mut m = parse::module(lex::tokens(text, id)?)?;
        for Name { text, at } in m.imports {
            if self.active.len() > 48 {
                return Err(at.error("E080", "import depth exceeded"));
            }
            let dep = if let Some(&other) = self.files.get(&text) {
                if self.active.contains(&other) {
                    return Err(at.error("E081", format!("cyclic import of '{text}'")));
                }
                other
            } else {
                let other = self.files.len();
                let src = load(&text)
                    .map_err(|msg| at.error("E080", format!("cannot import '{text}': {msg}")))?;
                self.files.insert(text, other);
                self.visit(other, &src, load)?;
                other
            };
            if self.access.imports[id].contains(&dep) {
                return Err(at.error("E080", "duplicate import"));
            }
            self.access.imports[id].push(dep);
        }
        for n in m
            .data
            .iter()
            .map(|d| &d.name)
            .chain(m.functions.iter().map(|f| &f.name))
        {
            if self.access.owners.insert(n.text.clone(), id).is_some() {
                return Err(n
                    .at
                    .error("E020", format!("duplicate declaration of '{}'", n.text)));
            }
        }
        for name in m.exports {
            self.access.exports.insert((id, name.text));
        }
        self.merged.data.append(&mut m.data);
        self.merged.functions.append(&mut m.functions);
        self.merged.tests.append(&mut m.tests);
        self.active.remove(&id);
        Ok(())
    }
}

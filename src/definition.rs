//! Editor navigation uses the same module loader and visibility rules as
//! compilation. A type error elsewhere in the program need not block a jump.
use crate::{
    ast::{ArmBody, Block, Definition, Expr, Kind, Name, Stmt},
    lex::{self, Tag},
    project, Pos, Result,
};

/// Resolve an identifier in the root buffer. Lines and Unicode scalar columns
/// start at one. File numbers follow the loader order used by `compile_package`.
pub fn definition_at(
    root: &str,
    source: &str,
    packages: &[String],
    line: usize,
    column: usize,
    mut load: impl FnMut(&str) -> std::result::Result<String, String>,
) -> Result<Option<Pos>> {
    let tokens = lex::tokens(source, 0)?;
    let Some(index) = tokens.iter().position(|t| {
        t.tag == Tag::Word
            && t.at.line == line
            && (t.at.column..t.at.column + t.value.len()).contains(&column)
    }) else {
        return Ok(None);
    };
    let mut start = index;
    while start >= 2 && tokens[start - 1].value == "::" && tokens[start - 2].tag == Tag::Word {
        start -= 2;
    }
    let previous = start.checked_sub(1).map(|i| tokens[i].value.as_ref());
    if previous == Some(".") || !crate::is_identifier(&tokens[index].value) {
        return Ok(None);
    }
    let (module, access) = project::collect(root, source, packages, &mut load)?;
    let at = tokens[start].at;
    let namespace = |alias: &str| {
        access.module(at, alias).map(|file| Pos {
            file,
            line: 1,
            column: 1,
        })
    };
    if previous == Some("import") {
        let mut end = index;
        while tokens[end + 1].value == "::" {
            end += 2;
        }
        if tokens[end + 1].value == "as" {
            end += 2;
        }
        return Ok(namespace(&tokens[end].value));
    }
    let parts: Vec<_> = tokens[start..=index]
        .iter()
        .step_by(2)
        .map(|t| t.value.as_ref())
        .collect();
    let prefix = parts[0];
    if start == index {
        if tokens[index + 1].value == "::" || previous == Some("as") {
            if let Some(pos) = namespace(prefix) {
                return Ok(Some(pos));
            }
        }
        if tokens[index + 1].value == ":" || matches!(previous, Some("let" | "var" | "for")) {
            return Ok(None);
        }
        for f in module.functions.iter().filter(|f| f.name.at.file == 0) {
            let params = f.params.iter().map(|(n, _)| n).collect();
            if let Some(pos) = local(&f.body, params, at) {
                return Ok(Some(pos));
            }
        }
        for (test, body) in &module.tests {
            if test.at.file == 0 {
                if let Some(pos) = local(body, vec![], at) {
                    return Ok(Some(pos));
                }
            }
        }
    }
    let (spelling, variant) = match parts.as_slice() {
        [name] => (name.to_string(), None),
        [alias, _] if namespace(alias).is_some() => (parts.join("::"), None),
        [owner, variant] => (owner.to_string(), Some(*variant)),
        [alias, owner, variant] => (format!("{alias}::{owner}"), Some(*variant)),
        _ => return Ok(None),
    };
    let symbol = access.resolve(at, &spelling)?;
    if let Some(data) = module.data.iter().find(|d| d.name.text == symbol) {
        return Ok(match (variant, &data.body) {
            (None, _) => Some(data.name.at),
            (Some(tag), Definition::Enum(tags)) => {
                tags.iter().find(|(n, _)| n.text == tag).map(|(n, _)| n.at)
            }
            _ => None,
        });
    }
    Ok(module
        .functions
        .iter()
        .find(|f| variant.is_none() && f.name.text == symbol)
        .map(|f| f.name.at))
}

fn binding(scope: &[&Name], name: &Name, at: Pos) -> Option<Pos> {
    if name.at != at {
        return None;
    }
    scope
        .iter()
        .rev()
        .find(|n| n.text == name.text)
        .map(|n| n.at)
}

// A binding becomes visible after its initializer and expires at the end
// of the enclosing block. Loop variables and arm payloads are scoped too.
fn local<'a>(block: &'a Block, mut scope: Vec<&'a Name>, at: Pos) -> Option<Pos> {
    for stmt in block {
        let result = match stmt {
            Stmt::Bind { name, value, .. } => {
                let found = expression(value, &scope, at);
                scope.push(name);
                found
            }
            Stmt::Assign(n, e) => binding(&scope, n, at).or_else(|| expression(e, &scope, at)),
            Stmt::Return(_, e) | Stmt::Do(e) => expression(e, &scope, at),
            Stmt::If(test, yes, no) => expression(test, &scope, at)
                .or_else(|| local(yes, scope.clone(), at))
                .or_else(|| local(no, scope.clone(), at)),
            Stmt::While(test, body) => {
                expression(test, &scope, at).or_else(|| local(body, scope.clone(), at))
            }
            Stmt::For(n, items, end, body) => expression(items, &scope, at)
                .or_else(|| end.as_ref().and_then(|e| expression(e, &scope, at)))
                .or_else(|| {
                    let mut inner = scope.clone();
                    inner.push(n);
                    local(body, inner, at)
                }),
        };
        if result.is_some() {
            return result;
        }
    }
    None
}

fn expression<'a>(e: &'a Expr, scope: &[&'a Name], at: Pos) -> Option<Pos> {
    let find = |v: &'a Expr| expression(v, scope, at);
    match &e.kind {
        Kind::Var(n) => binding(scope, n, at),
        Kind::Try(inner) | Kind::Field(inner, _) | Kind::Unary(_, inner) => find(inner),
        Kind::Binary(a, _, b) | Kind::Index(a, b) => find(a).or_else(|| find(b)),
        Kind::Call(_, _, args) => args.iter().find_map(|(_, e)| find(e)),
        Kind::Items(items, _) => items.iter().find_map(find),
        Kind::Map(pairs) => pairs.iter().find_map(|(k, v)| find(k).or_else(|| find(v))),
        Kind::Match(value, arms) => find(value).or_else(|| {
            arms.iter().find_map(|arm| {
                let mut inner = scope.to_vec();
                inner.extend(&arm.bindings);
                match &arm.body {
                    ArmBody::Value(v) => expression(v, &inner, at),
                    ArmBody::Block(b) => local(b, inner, at),
                }
            })
        }),
        Kind::Int(_) | Kind::Text(_) | Kind::Float(_) | Kind::Bool(_) => None,
    }
}

/// A top-level source declaration. Positions follow the loader order, just
/// like diagnostics. Private declarations are included for workspace search.
pub struct Symbol {
    pub name: String,
    pub kind: &'static str,
    pub at: Pos,
    pub public: bool,
}

/// Index the reachable modules without requiring successful type checking.
pub fn project_symbols(
    root: &str,
    source: &str,
    packages: &[String],
    mut load: impl FnMut(&str) -> std::result::Result<String, String>,
) -> Result<Vec<Symbol>> {
    let mut paths = vec![String::new()];
    let (module, _) = project::collect(root, source, packages, &mut |path| {
        paths.push(format!("{path}::"));
        load(path)
    })?;
    let mut symbols =
        Vec::with_capacity(module.functions.len() + module.data.len() + module.tests.len());
    let mut declaration = |n: Name, public, kind| {
        // Only the loader can add the module prefix to a declaration.
        let name = if let Some((_, original)) = n
            .text
            .strip_prefix("__kg_mod_")
            .and_then(|tail| tail.split_once('_'))
        {
            original.to_owned()
        } else {
            n.text
        };
        symbols.push(Symbol {
            public,
            name,
            at: n.at,
            kind,
        });
    };
    for f in module.functions {
        declaration(f.name, f.exported, "fn");
    }
    for data in module.data {
        declaration(
            data.name,
            data.exported,
            match data.body {
                Definition::Record(_) => "struct",
                Definition::Enum(_) => "enum",
            },
        );
    }
    for (test, _) in module.tests {
        let name = test
            .text
            .strip_prefix(&paths[test.at.file])
            .unwrap_or(&test.text)
            .to_owned();
        symbols.push(Symbol {
            name,
            at: test.at,
            public: false,
            kind: "test",
        });
    }
    symbols.sort_unstable_by_key(|s| (s.at.file, s.at.line, s.at.column));
    Ok(symbols)
}

/// For each declaration in a parsed module, locate the name, the first
/// keyword and the source of its signature. Token offsets skip comments,
/// string contents and UTF-8 byte/column differences.
pub fn declaration_headers(source: &str) -> Result<Vec<(Pos, Pos, &str)>> {
    let tokens = lex::tokens(source, 0)?;
    let mut headers = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        if t.tag != Tag::Word || !matches!(&*t.value, "fn" | "enum" | "struct") {
            continue;
        }
        let Some(name) = tokens.get(i + 1).filter(|n| n.tag == Tag::Word) else {
            continue;
        };
        let mut first = i;
        if i >= 2 && tokens[i - 2].tag == Tag::Word && tokens[i - 2].value == "extern" {
            first -= 2;
        }
        if first > 0 && tokens[first - 1].tag == Tag::Word && tokens[first - 1].value == "pub" {
            first -= 1;
        }
        let start = &tokens[first];
        let end = tokens[i + 2..]
            .iter()
            .find(|n| match n.tag {
                Tag::Symbol => matches!(&*n.value, "{" | ";"),
                Tag::Word => matches!(
                    &*n.value,
                    "pub" | "extern" | "fn" | "struct" | "enum" | "test" | "import"
                ),
                _ => false,
            })
            .map_or(source.len(), |n| n.offset);
        headers.push((name.at, start.at, source[start.offset..end].trim_end()));
    }
    Ok(headers)
}

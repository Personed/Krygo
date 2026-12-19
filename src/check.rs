//! Validate signatures first, then lower each checked body to a Rust function.
//! All identifiers reaching the backend are ASCII and use distinct prefixes.
use crate::{ast::*, Pos, Result, Target};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

mod expression;

const SCALARS: &[&str] = &["Int", "Float", "Bool", "String"];
const BUILTINS: &[&str] = &[
    "print",
    "input",
    "now_ms",
    "len",
    "str",
    "assert",
    "assert_eq",
];
const START: Pos = Pos { line: 1, column: 1 };

fn rust_type(ty: &str) -> String {
    match ty {
        "Int" => "i64".into(),
        "Float" => "f64".into(),
        "Bool" => "bool".into(),
        "String" => "String".into(),
        "Unit" => "()".into(),
        _ => format!("Record_{ty}"),
    }
}
fn result_type(f: &Function) -> &str {
    f.result.as_ref().map_or("Unit", |n| n.text.as_str())
}
fn same(at: Pos, expected: &str, got: &str) -> Result<()> {
    if expected != got {
        return Err(at.error("E030", format!("expected {expected}, found {got}")));
    }
    Ok(())
}
fn unique<'a>(seen: &mut HashSet<&'a str>, name: &'a Name) -> Result<()> {
    if !seen.insert(&name.text) {
        return Err(name
            .at
            .error("E020", format!("duplicate declaration of '{}'", name.text)));
    }
    Ok(())
}
fn record<'a>(module: &'a Module, name: &str) -> Option<&'a Fields> {
    module
        .records
        .iter()
        .find(|(n, _)| n.text == name)
        .map(|(_, fields)| fields)
}
fn value_type(module: &Module, ty: &Name) -> Result<()> {
    if !SCALARS.contains(&ty.text.as_str()) && record(module, &ty.text).is_none() {
        return Err(ty
            .at
            .error("E021", format!("unknown value type '{}'", ty.text)));
    }
    Ok(())
}
fn fields_ok(module: &Module, fields: &Fields) -> Result<()> {
    let mut seen = HashSet::new();
    for (name, ty) in fields {
        unique(&mut seen, name)?;
        value_type(module, ty)?;
    }
    Ok(())
}

// A by-value record needs finite size. Resolve the dependency graph a layer at a time.
fn layouts(module: &Module) -> Result<()> {
    let mut done: HashSet<&str> = SCALARS.iter().copied().collect();
    let mut pending: Vec<_> = module.records.iter().collect();
    while !pending.is_empty() {
        let prev = pending.len();
        pending.retain(|(name, fields)| {
            if fields.iter().all(|(_, ty)| done.contains(ty.text.as_str())) {
                done.insert(&name.text);
                false
            } else {
                true
            }
        });
        if pending.len() == prev {
            let name = &pending[0].0;
            return Err(name.at.error(
                "E022",
                format!(
                    "{} depends on a recursive record with no finite size",
                    name.text
                ),
            ));
        }
    }
    Ok(())
}

fn signatures(module: &Module, target: Target) -> Result<()> {
    let mut names: HashSet<&str> = SCALARS.iter().chain(BUILTINS).copied().collect();
    names.insert("Unit");
    for (name, fields) in &module.records {
        if name.text == "main" {
            return Err(name
                .at
                .error("E020", "main is reserved for the entry function"));
        }
        unique(&mut names, name)?;
        fields_ok(module, fields)?;
    }
    layouts(module)?;
    let mut entry = false;
    for f in &module.functions {
        unique(&mut names, &f.name)?;
        fields_ok(module, &f.params)?;
        if let Some(ty) = &f.result {
            if ty.text != "Unit" {
                value_type(module, ty)?;
            }
        }
        let mut effects = HashSet::new();
        for effect in &f.effects {
            unique(&mut effects, effect)?;
            if !matches!(effect.text.as_str(), "Console" | "Clock") {
                return Err(effect.at.error(
                    "E023",
                    format!(
                        "unknown effect '{}', expected Console or Clock",
                        effect.text
                    ),
                ));
            }
        }
        if f.name.text == "main" {
            entry = true;
            if !f.params.is_empty() || result_type(f) != "Unit" {
                return Err(f
                    .name
                    .at
                    .error("E024", "main takes no arguments and returns Unit"));
            }
        }
    }
    let mut tests = HashSet::new();
    for (name, _) in &module.tests {
        unique(&mut tests, name)?;
    }
    if target == Target::Application && !entry {
        return Err(START.error("E024", "missing entry point fn main()"));
    }
    if target == Target::Tests && tests.is_empty() {
        return Err(START.error("E025", "no tests in this file"));
    }
    Ok(())
}

pub fn generate(module: &Module, target: Target) -> Result<String> {
    signatures(module, target)?;
    let mut out = String::new();
    for (name, fields) in &module.records {
        writeln!(
            out,
            "#[derive(Clone,Debug,PartialEq)] struct Record_{} {{",
            name.text
        )
        .unwrap();
        for (field, ty) in fields {
            writeln!(out, "field_{}: {},", field.text, rust_type(&ty.text)).unwrap();
        }
        out.push_str("}\n");
    }
    for f in &module.functions {
        let mut cx = Context::new(module, Some(f));
        write!(out, "fn function_{}(rt: &Runtime", f.name.text).unwrap();
        for (name, ty) in &f.params {
            write!(out, ", v_{}: {}", name.text, rust_type(&ty.text)).unwrap();
            cx.bind(name, &ty.text, false)?;
        }
        writeln!(out, ") -> {} {{", rust_type(result_type(f))).unwrap();
        let returns = cx.body(&f.body, &mut out)?;
        if result_type(f) != "Unit" && !returns {
            return Err(f.name.at.error(
                "E031",
                format!(
                    "{} must return {} on every path",
                    f.name.text,
                    result_type(f)
                ),
            ));
        }
        out.push_str("}\n");
    }
    let mut runner = String::new();
    for (i, (name, body)) in module.tests.iter().enumerate() {
        let mut cx = Context::new(module, None);
        let mut code = String::new();
        cx.body(body, &mut code)?;
        if target == Target::Tests {
            writeln!(out, "fn test_{i}(rt: &Runtime) {{\n{code}}}").unwrap();
            writeln!(
                runner,
                "println!(\"test {{}}\", {:?}); test_{i}(&rt);",
                name.text
            )
            .unwrap();
        }
    }
    if target == Target::Check {
        return Ok(String::new());
    }
    out.push_str("fn main() {\n    let rt = Runtime::start();\n");
    if target == Target::Tests {
        out.push_str(&runner);
        writeln!(out, "println!(\"{} passed\");", module.tests.len()).unwrap();
    } else {
        out.push_str("    function_main(&rt);\n");
    }
    out.push_str("    rt.finish();\n}\n");
    Ok(format!("{}\n{out}", include_str!("runtime.rs")))
}

struct Binding {
    ty: String,
    mutable: bool,
}

struct Context<'a> {
    module: &'a Module,
    function: Option<&'a Function>,
    scopes: Vec<HashMap<String, Binding>>,
}
impl<'a> Context<'a> {
    fn new(module: &'a Module, function: Option<&'a Function>) -> Self {
        Self {
            module,
            function,
            scopes: vec![HashMap::new()],
        }
    }
    fn bind(&mut self, name: &Name, ty: &str, mutable: bool) -> Result<()> {
        let scope = self.scopes.last_mut().unwrap();
        if scope.contains_key(&name.text) {
            return Err(name.at.error(
                "E020",
                format!("'{}' already exists in this scope", name.text),
            ));
        }
        scope.insert(
            name.text.clone(),
            Binding {
                ty: ty.into(),
                mutable,
            },
        );
        Ok(())
    }
    fn lookup(&self, name: &Name) -> Result<&Binding> {
        self.scopes
            .iter()
            .rev()
            .find_map(|s| s.get(&name.text))
            .ok_or_else(|| {
                name.at
                    .error("E032", format!("unknown binding '{}'", name.text))
            })
    }
    fn effect(&self, call: &Name, required: &str) -> Result<()> {
        match self.function {
            Some(f) if f.effects.iter().any(|n| n.text == required) => Ok(()),
            Some(f) => {
                let mut uses: Vec<_> = f.effects.iter().map(|n| n.text.as_str()).collect();
                uses.push(required);
                Err(call.at.error(
                    "E040",
                    format!(
                        "{} requires {required}. Declare 'uses {}' on {} or pass the value in",
                        call.text,
                        uses.join(", "),
                        f.name.text
                    ),
                ))
            }
            None => Err(call.at.error(
                "E040",
                format!("tests are pure. {} requires {required}", call.text),
            )),
        }
    }
    fn nested(&mut self, block: &Block, output: &mut String) -> Result<bool> {
        self.scopes.push(HashMap::new());
        let returns = self.body(block, output)?;
        self.scopes.pop();
        Ok(returns)
    }
    fn body(&mut self, block: &Block, out: &mut String) -> Result<bool> {
        let mut returns = false;
        for stmt in block {
            if returns {
                return Err(stmt
                    .pos()
                    .error("E033", "unreachable statement after return"));
            }
            match stmt {
                Stmt::Bind {
                    mutable,
                    name,
                    annotation,
                    value,
                } => {
                    let v = self.expr(value)?;
                    if v.ty == "Unit" {
                        return Err(name.at.error("E034", "cannot store a Unit result"));
                    }
                    if let Some(ty) = annotation {
                        value_type(self.module, ty)?;
                        same(value.at, &ty.text, &v.ty)?;
                    }
                    self.bind(name, &v.ty, *mutable)?;
                    let marker = if *mutable { "mut " } else { "" };
                    writeln!(out, "let {marker}v_{} = {};", name.text, v.code).unwrap();
                }
                Stmt::Assign(name, value) => {
                    let binding = self.lookup(name)?;
                    if !binding.mutable {
                        return Err(name.at.error(
                            "E035",
                            format!("'{}' is immutable. Declare a var to reassign it", name.text),
                        ));
                    }
                    let v = self.expr(value)?;
                    same(value.at, &binding.ty, &v.ty)?;
                    writeln!(out, "v_{} = {};", name.text, v.code).unwrap();
                }
                Stmt::Return(at, value) => {
                    let Some(f) = self.function else {
                        return Err(at.error("E036", "return is only valid inside a function"));
                    };
                    let v = self.expr(value)?;
                    same(value.at, result_type(f), &v.ty)?;
                    writeln!(out, "return {};", v.code).unwrap();
                    returns = true;
                }
                Stmt::If(cond, yes, no) => {
                    let v = self.expect(cond, "Bool")?;
                    writeln!(out, "if {v} {{").unwrap();
                    let a = self.nested(yes, out)?;
                    out.push_str("} else {\n");
                    let b = self.nested(no, out)?;
                    out.push_str("}\n");
                    returns = a && b;
                }
                Stmt::While(cond, body) => {
                    let v = self.expect(cond, "Bool")?;
                    writeln!(out, "while {v} {{").unwrap();
                    self.nested(body, out)?;
                    out.push_str("}\n");
                }
                Stmt::For(name, start, end, body) => {
                    let a = self.expect(start, "Int")?;
                    let b = self.expect(end, "Int")?;
                    writeln!(out, "for v_{} in ({a})..({b}) {{", name.text).unwrap();
                    self.scopes.push(HashMap::new());
                    self.bind(name, "Int", false)?;
                    self.body(body, out)?;
                    self.scopes.pop();
                    out.push_str("}\n");
                }
                Stmt::Do(expr) => {
                    let code = self.expect(expr, "Unit")?;
                    writeln!(out, "{code};").unwrap();
                }
            }
        }
        Ok(returns)
    }
}

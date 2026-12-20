//! Semantic analysis. All expressions receive a concrete or parameterized type.
//! The checker never constructs backend source text.
use crate::{
    ast::{self, Name},
    ir::*,
    Pos, Result, Target,
};
use std::collections::{HashMap, HashSet};
mod callbacks;
mod calls;
mod expression;
mod patterns;
mod types;
use types::*;

const BUILTINS: &[&str] = &[
    "print",
    "input",
    "now_ms",
    "len",
    "str",
    "assert",
    "assert_eq",
    "get",
    "set",
    "put",
    "push",
    "keys",
    "values",
    "contains",
    "remove",
    "is_some",
    "is_ok",
    "unwrap_or",
    "trim",
    "split",
    "parse_int",
    "Some",
    "None",
    "Ok",
    "Err",
];
const START: Pos = Pos {
    file: 0,
    line: 1,
    column: 1,
};
fn same(at: Pos, expected: &Ty, actual: &Ty) -> Result<()> {
    if expected != actual {
        return Err(at.error("E030", format!("expected {expected}, found {actual}")));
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
fn stored(at: Pos, ty: &Ty) -> Result<()> {
    if *ty == Ty::Unit {
        return Err(at.error("E034", "cannot store a Unit result"));
    }
    Ok(())
}

pub(crate) fn validate(
    m: &ast::Module,
    access: crate::project::Access,
    target: Target,
) -> Result<Program> {
    validate_bodies(m, access, target, &[], true)
}

/// Validate body semantics without building a retained program. Object and
/// Wasm emission also use Target::Check and still require the complete IR.
pub(crate) fn check_only(
    m: &ast::Module,
    access: crate::project::Access,
    reused: &[bool],
) -> Result<()> {
    validate_bodies(m, access, Target::Check, reused, false).map(drop)
}

fn validate_bodies(
    m: &ast::Module,
    access: crate::project::Access,
    target: Target,
    reused: &[bool],
    emit: bool,
) -> Result<Program> {
    debug_assert!(reused.is_empty() || target == Target::Check);
    let table = Symbols::collect(m, access, target)?;
    let mut functions = Vec::new();
    for (f, sig) in m.functions.iter().zip(&table.functions) {
        if reused.get(f.name.at.file) == Some(&true) {
            continue;
        }
        let mut cx = Context::new(&table, Some(sig));
        for ((name, _), (_, ty)) in f.params.iter().zip(&sig.params) {
            cx.bind(name, ty, false)?;
        }
        let (body, returns) = cx.body(&f.body)?;
        if f.foreign.is_none() && sig.result != Ty::Unit && !returns {
            return Err(f.name.at.error(
                "E031",
                format!("{} must return {} on every path", sig.name, sig.result),
            ));
        }
        if !emit {
            continue;
        }
        functions.push(Function {
            at: f.name.at,
            exported: f.exported && f.name.at.file == 0,
            foreign: f.foreign.clone(),
            sig: sig.clone(),
            body,
        });
    }
    let mut tests = vec![];
    for (name, body) in &m.tests {
        if reused.get(name.at.file) == Some(&true) {
            continue;
        }
        let mut cx = Context::new(&table, None);
        let stmts = cx.body(body)?.0;
        if emit {
            tests.push((name.text.clone(), stmts));
        }
    }
    Ok(Program {
        // Option and Result use the native representation. Emit all other types.
        types: table
            .data
            .into_iter()
            .filter(|d| !matches!(d.name.as_str(), "Option" | "Result" | "Task"))
            .collect(),
        functions,
        tests,
    })
}

struct Binding {
    ty: Ty,
    mutable: bool,
}
struct Context<'a> {
    table: &'a Symbols,
    function: Option<&'a Signature>,
    scopes: Vec<HashMap<String, Binding>>,
}
impl<'a> Context<'a> {
    fn new(table: &'a Symbols, function: Option<&'a Signature>) -> Self {
        Self {
            table,
            function,
            scopes: vec![HashMap::new()],
        }
    }
    fn resolve(&self, s: &ast::Spec) -> Result<Ty> {
        self.table
            .resolve(s, self.function.map_or(&[], |f| &f.generics))
    }
    fn bind(&mut self, name: &Name, ty: &Ty, mutable: bool) -> Result<()> {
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
                ty: ty.clone(),
                mutable,
            },
        );
        Ok(())
    }
    fn find(&self, name: &Name) -> Option<&Binding> {
        self.scopes.iter().rev().find_map(|s| s.get(&name.text))
    }
    fn effect(&self, call: &Name, required: Effect) -> Result<()> {
        match self.function {
            Some(f) if f.effects.contains(&required) => Ok(()),
            Some(f) => {
                let mut names: Vec<_> = f.effects.iter().map(|e| e.name()).collect();
                names.push(required.name());
                Err(call.at.error(
                    "E040",
                    format!(
                        "{} requires {}. Declare 'uses {}' on {} or pass the value in",
                        call.text,
                        required.name(),
                        names.join(", "),
                        f.name
                    ),
                ))
            }
            None => Err(call.at.error(
                "E040",
                format!("tests are pure. {} requires {}", call.text, required.name()),
            )),
        }
    }
    fn nested(&mut self, block: &ast::Block) -> Result<(Block, bool)> {
        self.scopes.push(HashMap::new());
        let body = self.body(block);
        self.scopes.pop();
        body
    }
    fn body(&mut self, block: &ast::Block) -> Result<(Block, bool)> {
        let mut returns = false;
        let mut out = Vec::with_capacity(block.len());
        for s in block {
            if returns {
                return Err(s.pos().error("E033", "unreachable statement after return"));
            }
            out.push(match s {
                ast::Stmt::Bind {
                    mutable,
                    name,
                    annotation,
                    value,
                } => {
                    let ty = annotation.as_ref().map(|a| self.resolve(a)).transpose()?;
                    let expr = self.expr(value, ty.as_ref())?;
                    stored(name.at, &expr.ty)?;
                    self.bind(name, &expr.ty, *mutable)?;
                    Stmt::Let(name.text.clone(), *mutable, expr)
                }
                ast::Stmt::Assign(name, e) => {
                    let b = self.find(name).ok_or_else(|| {
                        name.at
                            .error("E032", format!("unknown binding '{}'", name.text))
                    })?;
                    if !b.mutable {
                        return Err(name.at.error(
                            "E035",
                            format!("'{}' is immutable. Declare a var to reassign it", name.text),
                        ));
                    }
                    let ty = b.ty.clone();
                    Stmt::Set(name.text.clone(), self.expr(e, Some(&ty))?)
                }
                ast::Stmt::Return(at, e) => {
                    let f = self.function.ok_or_else(|| {
                        at.error("E036", "return is only valid inside a function")
                    })?;
                    returns = true;
                    Stmt::Return(self.expr(e, Some(&f.result))?)
                }
                ast::Stmt::If(cond, yes, no) => {
                    let c = self.expr(cond, Some(&Ty::Bool))?;
                    let (a, r) = self.nested(yes)?;
                    let (b, s) = self.nested(no)?;
                    returns = r && s;
                    Stmt::If(c, a, b)
                }
                ast::Stmt::While(cond, body) => {
                    Stmt::While(self.expr(cond, Some(&Ty::Bool))?, self.nested(body)?.0)
                }
                ast::Stmt::For(name, source, end, body) => {
                    let first = self.expr(source, end.as_ref().map(|_| &Ty::Int))?;
                    let last = end
                        .as_ref()
                        .map(|e| self.expr(e, Some(&Ty::Int)))
                        .transpose()?;
                    let ty = match (&first.ty, &last) {
                        (Ty::Int, Some(_)) => &Ty::Int,
                        (Ty::List(t) | Ty::Array(t, _) | Ty::Map(t, _), None) => t.as_ref(),
                        _ => {
                            return Err(source
                                .at
                                .error("E063", "for expects a list, array, map or integer range"))
                        }
                    };
                    self.scopes.push(HashMap::new());
                    self.bind(name, ty, false)?;
                    let loop_body = self.body(body)?.0;
                    self.scopes.pop();
                    Stmt::For(name.text.clone(), first, last, loop_body)
                }
                ast::Stmt::Do(e) => {
                    let action = self.expr(e, Some(&Ty::Unit))?;
                    returns = action.returns();
                    Stmt::Eval(action)
                }
            });
        }
        Ok((out, returns))
    }
}

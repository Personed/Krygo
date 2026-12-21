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
pub(crate) use types::Symbols;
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
    let mut table = Symbols::collect(m, access, target)?;
    validate_cached(m, &mut table, None, &[], false).map(|(program, _)| program)
}

/// Validate body semantics without building a retained program. Object and
/// Wasm emission also use Target::Check and still require the complete IR.
pub(crate) fn check_only(m: &ast::Module, access: crate::project::Access) -> Result<Symbols> {
    let table = Symbols::collect(m, access, Target::Check)?;
    validate_selected(m, &table, &[])?;
    Ok(table)
}

pub(crate) fn validate_selected(m: &ast::Module, table: &Symbols, skip: &[bool]) -> Result<()> {
    // All declarations are immutable now. Validate independent modules in
    // parallel but report the first failure in normal source order.
    let mut groups = Vec::new();
    let mut start = 0;
    for (i, f) in m.functions.iter().enumerate() {
        if f.name.at.file != m.functions[start].name.at.file {
            groups.push(start..i);
            start = i;
        }
    }
    groups.push(start..m.functions.len());
    let validate = |range: std::ops::Range<usize>| -> Result<()> {
        for i in range {
            let f = &m.functions[i];
            if f.foreign.is_none() && !skip.get(i).copied().unwrap_or(false) {
                check_body(table, Some(i), f.name.at, &f.body)?;
            }
        }
        Ok(())
    };
    // Avoid OS thread startup and cross-thread allocator traffic on small
    // modules. Keep the caller busy with the first group on parallel runs.
    let statements = m.functions.iter().map(|f| f.body.len()).sum::<usize>();
    if groups.len() > 1 && statements >= 4096 {
        let threads = std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(4);
        std::thread::scope(|scope| {
            let mut jobs = vec![];
            let mut chunks = groups.chunks(groups.len().div_ceil(threads));
            let first = chunks.next().unwrap();
            for group in chunks {
                let range = group[0].start..group.last().unwrap().end;
                jobs.push(scope.spawn(move || validate(range)));
            }
            validate(first[0].start..first.last().unwrap().end)?;
            for job in jobs {
                job.join().expect("module checker")?;
            }
            Ok(())
        })?;
    } else {
        validate(0..m.functions.len())?;
    }
    for (i, (name, body)) in m.tests.iter().enumerate() {
        if !skip.get(m.functions.len() + i).copied().unwrap_or(false) {
            check_body(table, None, name.at, body)?;
        }
    }
    Ok(())
}

pub(crate) fn check_body(
    table: &Symbols,
    index: Option<usize>,
    at: Pos,
    body: &ast::Block,
) -> Result<()> {
    let signature = index.map(|i| &table.functions[i]);
    if signature.is_some_and(|sig| expression::scalar_return(sig, body)) {
        return Ok(());
    }
    typed_body(table, index, at, body).map(drop)
}

pub(crate) fn typed_body(
    table: &Symbols,
    index: Option<usize>,
    at: Pos,
    body: &ast::Block,
) -> Result<Block> {
    let signature = index.map(|i| &table.functions[i]);
    let mut cx = Context::new(table, signature);
    if let Some(sig) = signature {
        // Symbols::collect has already validated the parameter declarations.
        for (name, ty) in &sig.params {
            cx.scopes.last_mut().unwrap().insert(
                name.clone(),
                Binding {
                    ty: ty.clone(),
                    mutable: false,
                },
            );
        }
    }
    let (typed, returns) = cx.body(body)?;
    if let Some(sig) = signature {
        if sig.result != Ty::Unit && !returns {
            return Err(at.error(
                "E031",
                format!("{} must return {} on every path", sig.name, sig.result),
            ));
        }
    }
    Ok(typed)
}

// Move unchanged typed bodies only after every new body has succeeded.
// A failed edit leaves the caller's last good program entirely intact.
pub(crate) fn validate_cached(
    m: &ast::Module,
    table: &mut Symbols,
    previous: Option<&mut Program>,
    skip: &[bool],
    retain_types: bool,
) -> Result<(Program, usize)> {
    let mut functions = Vec::with_capacity(m.functions.len());
    let mut reused = Vec::new();
    let mut checked = 0;
    for (i, (f, sig)) in m.functions.iter().zip(&table.functions).enumerate() {
        if skip.get(i) == Some(&true)
            && previous
                .as_ref()
                .filter(|p| p.functions.len() == m.functions.len())
                .and_then(|p| p.functions.get(i))
                .is_some_and(|prior| {
                    prior.at == f.name.at
                        && prior.sig == *sig
                        && prior.foreign == f.foreign
                        && prior.exported == (f.exported && f.name.at.file == 0)
                })
        {
            reused.push(i);
            continue;
        }
        checked += usize::from(f.foreign.is_none());
        let mut cx = Context::new(table, Some(sig));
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
        let mut cx = Context::new(table, None);
        let stmts = cx.body(body)?.0;
        tests.push((name.text.clone(), stmts));
    }
    if let Some(old) = previous.filter(|_| !reused.is_empty()) {
        let mut fresh = functions.into_iter();
        let mut keep = reused.into_iter().peekable();
        functions = std::mem::take(&mut old.functions)
            .into_iter()
            .enumerate()
            .map(|(i, f)| {
                if keep.next_if_eq(&i).is_some() {
                    f
                } else {
                    fresh.next().expect("newly checked function")
                }
            })
            .collect();
    }
    let data = if retain_types {
        table.data.clone()
    } else {
        std::mem::take(&mut table.data)
    };
    Ok((
        Program {
            // Option and Result use the native representation. Emit all other types.
            types: data
                .into_iter()
                .filter(|d| !matches!(d.name.as_str(), "Option" | "Result" | "Task"))
                .collect(),
            functions,
            tests,
        },
        checked + m.tests.len(),
    ))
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

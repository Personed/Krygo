//! Assign a distinct internal symbol to each concrete instantiation. Work
//! through a queue so ordinary recursion and mutual recursion share a body.
use super::*;
use ir::{ArmBody, Expr, Generic, Kind, Stmt, Ty};
use std::collections::HashMap;

pub(super) struct Bindings<'a> {
    pub params: &'a [Generic],
    pub types: &'a [Ty],
}
impl Bindings<'_> {
    /// Apply all replacements simultaneously. Never substitute a parameter
    /// into a type that has already been substituted.
    pub fn apply(&self, t: &mut Ty) {
        match t {
            Ty::Param(p) => {
                let index = self
                    .params
                    .iter()
                    .position(|v| v == p)
                    .expect("checked type");
                *t = self.types[index].clone();
            }
            Ty::List(t) | Ty::Array(t, _) => self.apply(t),
            Ty::Map(k, v) => {
                self.apply(k);
                self.apply(v);
            }
            Ty::Named(_, args) => {
                for arg in args {
                    self.apply(arg)
                }
            }
            _ => (),
        }
    }
}

// Bound the type arguments as well as the expanded runtime layout.
// A recursive list can double its arguments at each descent even when
// only one field has been visited at each level.
pub(super) fn finite(args: &[Ty]) -> bool {
    fn fits(t: &Ty, depth: usize, nodes: &mut usize) -> bool {
        if depth == 0 || *nodes == 0 {
            return false;
        }
        *nodes -= 1;
        let mut child = |t: &Ty| fits(t, depth - 1, nodes);
        match t {
            Ty::List(t) | Ty::Array(t, _) => child(t),
            Ty::Map(k, v) => child(k) && child(v),
            Ty::Named(_, ts) => ts.iter().all(child),
            _ => true,
        }
    }
    let mut budget = 1024;
    args.iter().all(|t| fits(t, 64, &mut budget))
}

#[derive(Default)]
struct Work {
    pending: Vec<(String, Vec<Ty>)>,
    known: HashMap<(String, Vec<Ty>), usize>,
}
impl Work {
    fn instance(&mut self, name: &mut String, args: &mut Vec<Ty>, at: Pos) -> Result<()> {
        if args.is_empty() {
            return Ok(());
        }
        // Polymorphic recursion through a cycle can otherwise generate
        // infinitely many types even in a statically well-typed program.
        if !finite(args) {
            return Err(at.error(
                "E101",
                "direct specialization type exceeds the layout limit",
            ));
        }
        let key = (std::mem::take(name), std::mem::take(args));
        let index = if let Some(&id) = self.known.get(&key) {
            id
        } else {
            if self.pending.len() >= 1024 {
                return Err(at.error("E101", "too many direct generic instantiations"));
            }
            let id = self.pending.len();
            self.pending.push(key.clone());
            self.known.insert(key, id);
            id
        };
        *name = format!("$specialized{index}");
        Ok(())
    }

    fn expr(&mut self, e: &mut Expr, bindings: &Bindings) -> Result<()> {
        bindings.apply(&mut e.ty);
        match &mut e.kind {
            Kind::Call(name, types, args) => {
                for t in types.iter_mut() {
                    bindings.apply(t);
                }
                self.instance(name, types, e.at)?;
                for arg in args {
                    self.expr(arg, bindings)?
                }
            }
            Kind::Field(x, _) | Kind::Repeat(x, _) | Kind::Unary(_, x) | Kind::Try(x) => {
                self.expr(x, bindings)?
            }
            Kind::Binary(l, _, r) => {
                self.expr(l, bindings)?;
                self.expr(r, bindings)?;
            }
            Kind::Map(entries) => {
                for (k, v) in entries {
                    self.expr(k, bindings)?;
                    self.expr(v, bindings)?;
                }
            }
            Kind::Record(fields) => {
                for (_, v) in fields {
                    self.expr(v, bindings)?
                }
            }
            Kind::Op(_, args) | Kind::Join(args) | Kind::Items(args) | Kind::Variant(_, args) => {
                for a in args {
                    self.expr(a, bindings)?
                }
            }
            Kind::Match(subject, arms) => {
                self.expr(subject, bindings)?;
                for arm in arms {
                    match &mut arm.body {
                        ArmBody::Value(v) => self.expr(v, bindings)?,
                        ArmBody::Block(body, _) => self.block(body, bindings)?,
                    }
                }
            }
            Kind::Int(_) | Kind::Bool(_) | Kind::Float(_) | Kind::Text(_) | Kind::Var(_) => (),
            Kind::Spawn(..) | Kind::ParallelMap(..) | Kind::Batch(..) | Kind::Serve(..) => {
                return Err(e
                    .at
                    .error("E101", "tasks and listeners require --target rust"))
            }
        }
        Ok(())
    }
    fn block(&mut self, body: &mut ir::Block, bindings: &Bindings) -> Result<()> {
        for stmt in body {
            match stmt {
                Stmt::Let(_, _, x) | Stmt::Set(_, x) | Stmt::Return(x) | Stmt::Eval(x) => {
                    self.expr(x, bindings)?
                }
                Stmt::If(cond, yes, no) => {
                    self.expr(cond, bindings)?;
                    self.block(yes, bindings)?;
                    self.block(no, bindings)?;
                }
                Stmt::While(cond, repeat) => {
                    self.expr(cond, bindings)?;
                    self.block(repeat, bindings)?;
                }
                Stmt::For(_, first, last, repeat) => {
                    self.expr(first, bindings)?;
                    if let Some(last) = last {
                        self.expr(last, bindings)?
                    }
                    self.block(repeat, bindings)?;
                }
            }
        }
        Ok(())
    }
}

pub(super) fn instantiate(
    program: &ir::Program,
    target: Target,
    backend: Backend,
) -> Result<Option<ir::Program>> {
    if backend == Backend::Object || !program.functions.iter().any(|f| !f.sig.generics.is_empty()) {
        return Ok(None);
    }
    let mut work = Work::default();
    let mut originals = HashMap::new();
    let mut functions = Vec::new();
    let empty = Bindings {
        params: &[],
        types: &[],
    };
    for f in &program.functions {
        if f.sig.generics.is_empty() {
            let mut f = f.clone();
            work.block(&mut f.body, &empty)?;
            functions.push(f);
        } else {
            originals.insert(&f.sig.name, f);
        }
    }
    let mut tests = vec![];
    if target == Target::Tests {
        tests.clone_from(&program.tests);
        for (_, body) in &mut tests {
            work.block(body, &empty)?
        }
    }
    let mut next = 0;
    while let Some((name, args)) = work.pending.get(next).cloned() {
        let mut f = originals[&name].clone();
        let params = std::mem::take(&mut f.sig.generics);
        let bindings = Bindings {
            params: &params,
            types: &args,
        };
        f.sig.name = format!("$specialized{next}");
        f.exported = false;
        for (_, ty) in &mut f.sig.params {
            bindings.apply(ty)
        }
        bindings.apply(&mut f.sig.result);
        work.block(&mut f.body, &bindings)?;
        functions.push(f);
        next += 1;
    }
    Ok(Some(ir::Program {
        types: program.types.clone(),
        functions,
        tests,
    }))
}

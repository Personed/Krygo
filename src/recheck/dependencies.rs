//! When imports, declaration names, types and visibility are unchanged, a
//! function signature affects only direct uses. Krygo has explicit result
//! types and effects, so a caller's own contract never changes implicitly.
use crate::{ast::*, project::Access};

pub(super) struct Dependencies<'a> {
    pub access: &'a Access,
    pub changed: &'a [bool],
}

impl Dependencies<'_> {
    fn name(&self, n: &Name) -> bool {
        self.access
            .resolve(n.at, &n.text)
            .ok()
            .and_then(|s| self.access.function(&s))
            .is_some_and(|id| self.changed[id])
    }

    fn expr(&self, e: &Expr) -> bool {
        let changed = |x: &Expr| self.expr(x);
        match &e.kind {
            // Callbacks are represented as ordinary variables until
            // checking. A same-named local may cause an extra recheck.
            Kind::Var(n) => self.name(n),
            Kind::Call(n, _, args) => self.name(n) || args.iter().any(|(_, v)| changed(v)),
            Kind::Try(x) | Kind::Field(x, _) | Kind::Unary(_, x) => changed(x),
            Kind::Binary(x, _, y) | Kind::Index(x, y) => changed(x) || changed(y),
            Kind::Items(items, _) => items.iter().any(changed),
            Kind::Map(items) => items.iter().any(|(x, y)| changed(x) || changed(y)),
            Kind::Match(x, arms) => {
                changed(x)
                    || arms.iter().any(|arm| match &arm.body {
                        ArmBody::Value(value) => changed(value),
                        ArmBody::Block(body) => self.block(body),
                    })
            }
            Kind::Int(_) | Kind::Float(_) | Kind::Bool(_) | Kind::Text(_) => false,
        }
    }

    pub fn block(&self, body: &Block) -> bool {
        body.iter().any(|s| match s {
            Stmt::Bind { value, .. }
            | Stmt::Assign(_, value)
            | Stmt::Return(_, value)
            | Stmt::Do(value) => self.expr(value),
            Stmt::If(value, yes, no) => self.expr(value) || self.block(yes) || self.block(no),
            Stmt::While(value, body) => self.expr(value) || self.block(body),
            Stmt::For(_, value, end, body) => {
                self.expr(value) || end.as_ref().is_some_and(|e| self.expr(e)) || self.block(body)
            }
        })
    }
}

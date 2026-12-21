//! Statically sized data in the direct encoders. Text slots are indices
//! into the program's sorted UTF-8 vocabulary. Lexicographic ordering and
//! equality therefore use the exact same instructions as integer comparisons.
use crate::ir::{self, ArmBody, Expr, Kind, Stmt};

pub(super) fn constant(e: &Expr) -> Option<String> {
    match &e.kind {
        Kind::Text(s) => Some(s.clone()),
        Kind::Binary(a, op, b) if op == "+" && e.ty == ir::Ty::Text => {
            let mut result = constant(a)?;
            result.push_str(&constant(b)?);
            Some(result)
        }
        _ => None,
    }
}
pub(super) fn vocabulary(p: &ir::Program) -> Vec<String> {
    fn expr(e: &Expr, pool: &mut Vec<String>) {
        if let Some(s) = constant(e) {
            pool.push(s);
            return;
        }
        match &e.kind {
            Kind::Op(_, args) | Kind::Call(_, _, args) | Kind::Items(args) | Kind::Join(args) => {
                for a in args {
                    expr(a, pool)
                }
            }
            Kind::Field(a, _) | Kind::Repeat(a, _) | Kind::Unary(_, a) => expr(a, pool),
            Kind::Binary(a, _, b) => {
                expr(a, pool);
                expr(b, pool)
            }
            Kind::Record(fields) => {
                for (_, v) in fields {
                    expr(v, pool)
                }
            }
            Kind::Match(v, arms) => {
                expr(v, pool);
                for arm in arms {
                    match &arm.body {
                        ArmBody::Block(b, _) => block(b, pool),
                        ArmBody::Value(x) => expr(x, pool),
                    }
                }
            }
            _ => (),
        }
    }
    fn block(b: &ir::Block, pool: &mut Vec<String>) {
        for stmt in b {
            match stmt {
                Stmt::Let(_, _, v) | Stmt::Set(_, v) | Stmt::Return(v) | Stmt::Eval(v) => {
                    expr(v, pool)
                }
                Stmt::If(v, y, n) => {
                    expr(v, pool);
                    block(y, pool);
                    block(n, pool)
                }
                Stmt::While(v, b) => {
                    expr(v, pool);
                    block(b, pool)
                }
                Stmt::For(_, a, end, b) => {
                    expr(a, pool);
                    if let Some(z) = end {
                        expr(z, pool)
                    }
                    block(b, pool)
                }
            }
        }
    }
    let mut pool = vec![];
    for f in &p.functions {
        block(&f.body, &mut pool)
    }
    for (_, b) in &p.tests {
        block(b, &mut pool)
    }
    pool.sort_unstable();
    pool.dedup();
    pool
}

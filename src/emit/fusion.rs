//! Reuse elements already visited by an ordered loop. A list update and
//! reduction can share a pass when neither snapshot escapes. Map reductions
//! can use the value next to the current key without a second tree search.
use super::{checked_op, expr, lists::binding};
use crate::ir::*;
use std::fmt::Write;

struct Step<'a> {
    index: &'a str,
    current: &'a str,
    saved: &'a str,
    reducing: bool,
}

impl Step<'_> {
    // Only allow scalar arithmetic and in-bounds reads at this index.
    // Neighbouring reads could observe writes from previous iterations.
    fn value(&self, e: &Expr) -> Option<String> {
        if e.ty != Ty::Int {
            return None;
        }
        match &e.kind {
            Kind::Int(_) | Kind::Var(_) => Some(expr(e)),
            Kind::Op(Op::UnwrapOr, args) if matches!(args[1].kind, Kind::Int(_) | Kind::Var(_)) => {
                let Kind::Op(Op::Get, get) = &args[0].kind else {
                    return None;
                };
                if !binding(&get[1], self.index) {
                    return None;
                }
                if binding(&get[0], self.current) && self.reducing {
                    Some("updated".into())
                } else if binding(&get[0], self.saved) || binding(&get[0], self.current) {
                    Some("original".into())
                } else {
                    None
                }
            }
            Kind::Binary(a, op, b) => {
                let left = self.value(a)?;
                let right = self.value(b)?;
                let op = checked_op(op);
                let call = format!("({left}).checked_{op}({right})");
                let at = format!("{},{}", e.at.line, e.at.column);
                Some(if self.reducing {
                    format!("({call}.ok_or(({at}))?)")
                } else {
                    format!("integer({call},{at})")
                })
            }
            _ => None,
        }
    }

    fn update(&self, body: &[Stmt]) -> Option<String> {
        let (last, locals) = body.split_last()?;
        let Stmt::Set(dst, rhs) = last else {
            return None;
        };
        let Kind::Op(Op::UnwrapOr, args) = &rhs.kind else {
            return None;
        };
        let Kind::Op(Op::Set, set) = &args[0].kind else {
            return None;
        };
        if dst != self.current
            || !binding(&set[0], dst)
            || !binding(&set[1], self.index)
            || !binding(&args[1], dst)
        {
            return None;
        }
        let mut code = String::new();
        for stmt in locals {
            let Stmt::Let(n, false, value) = stmt else {
                return None;
            };
            writeln!(code, "let v_{n} = {};", self.value(value)?).unwrap();
        }
        code.push_str(&self.value(&set[2])?);
        Some(code)
    }
}

// A single scalar assignment with checked arithmetic cannot replace or
// mutate the map. The only permitted lookup is at the current key, which
// is present by construction. Both names refer to the same unchanged map.
pub(super) fn map_fold(key: &str, source: &Expr, body: &Block) -> Option<String> {
    let (Kind::Var(name), Ty::Map(k, v), [Stmt::Set(dst, rhs)]) =
        (&source.kind, &source.ty, body.as_slice())
    else {
        return None;
    };
    if **k != Ty::Int || **v != Ty::Int {
        return None;
    }
    let value = Step {
        index: key,
        current: name,
        saved: name,
        reducing: false,
    }
    .value(rhs)?;
    Some(format!(
        "for (&v_{key}, &original) in v_{name}.iter() {{ v_{dst} = {value}; }}"
    ))
}

fn full_range(first: &Expr, end: &Expr, list: &str) -> bool {
    matches!(first.kind, Kind::Int(0))
        && matches!(&end.kind, Kind::Op(Op::Len,args) if binding(&args[0],list))
}

// Reject unknown uses conservatively, including inner blocks. An outer
// variable could still be read by its parent or at the next loop iteration.
fn dead_after(rest: &[Stmt], list: &str, saved: &str) -> bool {
    fn independent(e: &Expr, a: &str, b: &str) -> bool {
        match &e.kind {
            Kind::Int(_) | Kind::Bool(_) | Kind::Float(_) | Kind::Text(_) => true,
            Kind::Var(n) => n != a && n != b,
            Kind::Op(_, args) | Kind::Call(_, _, args) => {
                args.iter().all(|arg| independent(arg, a, b))
            }
            Kind::Binary(l, _, r) => independent(l, a, b) && independent(r, a, b),
            _ => false,
        }
    }
    rest.iter().all(|s| match s {
        Stmt::Return(e) | Stmt::Eval(e) => independent(e, list, saved),
        _ => false,
    })
}

pub(super) fn reduce(stmts: &Block, index: usize) -> Option<String> {
    let [Stmt::Let(saved, false, copy), Stmt::For(i, lo, Some(hi), body), Stmt::Let(acc, true, init), Stmt::For(j, a, Some(b), fold), rest @ ..] =
        &stmts[index..]
    else {
        return None;
    };
    let Kind::Var(list) = &copy.kind else {
        return None;
    };
    let [Stmt::Set(dst, rhs)] = fold.as_slice() else {
        return None;
    };
    if !matches!(&copy.ty, Ty::List(t) if **t == Ty::Int)
        || !matches!(init.kind, Kind::Int(_))
        || acc != dst
        || !full_range(lo, hi, list)
        || !full_range(a, b, list)
        || !stmts[..index]
            .iter()
            .any(|s| matches!(s, Stmt::Let(n,true,_) if n==list))
        || !dead_after(rest, list, saved)
    {
        return None;
    }
    let update = Step {
        index: i,
        current: list,
        saved,
        reducing: false,
    }
    .update(body)?;
    let combine = Step {
        index: j,
        current: list,
        saved,
        reducing: true,
    }
    .value(rhs)?;
    let initial = expr(init);
    // Finish all updates even after a failed reduction. A later error in
    // the first loop must take priority over any error in the second.
    Some(format!(
        "let mut v_{acc} = {{
            let mut folded: Result<i64,(usize,usize)> = Ok({initial});
            for (offset, &original) in v_{list}.iter().enumerate() {{
                let updated = {{let v_{i}=offset as i64; {update}}};
                folded=folded.and_then(|v_{acc}| {{let v_{j}=offset as i64; Ok({combine})}});
            }}
            folded.unwrap_or_else(|(line,col)|arithmetic_error(line,col))
        }};"
    ))
}

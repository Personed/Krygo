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

fn independent(e: &Expr, a: &str, b: &str) -> bool {
    match &e.kind {
        Kind::Int(_) | Kind::Bool(_) | Kind::Float(_) | Kind::Text(_) => true,
        Kind::Var(n) => n != a && n != b,
        Kind::Items(args) | Kind::Op(_, args) | Kind::Call(_, _, args) => {
            args.iter().all(|arg| independent(arg, a, b))
        }
        Kind::Binary(l, _, r) => independent(l, a, b) && independent(r, a, b),
        _ => false,
    }
}

// Reject unknown uses conservatively, including inner blocks. An outer
// variable could still be read by its parent or at the next loop iteration.
pub(super) fn dead_after(rest: &[Stmt], list: &str, saved: &str) -> bool {
    rest.iter().all(|s| match s {
        Stmt::Return(e) | Stmt::Eval(e) => independent(e, list, saved),
        _ => false,
    })
}

// Only replace the list binding when the immediately following pair of
// loops consumes that same list and neither snapshot is needed again.
pub(super) fn stream(stmts: &[Stmt], index: usize, functions: &[Function]) -> Option<String> {
    let [Stmt::Let(name, true, init), Stmt::Let(_, false, copy), ..] = &stmts[index..] else {
        return None;
    };
    if !binding(copy, name) || !matches!(&init.ty, Ty::List(t) if **t == Ty::Int) {
        return None;
    }
    let iter = super::ranges::producer(functions, init)?;
    let code = reduce(stmts, index + 1)?;
    Some(format!("let v_{name} = {iter};\n{code}"))
}

pub(super) fn reduce(stmts: &[Stmt], index: usize) -> Option<String> {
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
            for (offset, original) in v_{list}.into_iter().enumerate() {{
                let updated = {{let v_{i}=offset as i64; {update}}};
                folded=folded.and_then(|v_{acc}| {{let v_{j}=offset as i64; Ok({combine})}});
            }}
            folded.unwrap_or_else(|(line,col)|arithmetic_error(line,col))
        }};"
    ))
}

// Recognize a pure trial-division loop. A small initial period bounds
// unrolling. Every increment follows a successful square comparison, so
// d <= sqrt(i64::MAX) and adding a positive i32 step cannot overflow.
pub(super) fn divisors(prev: &Stmt, cond: &Expr, body: &[Stmt]) -> Option<String> {
    fn binary<'a>(e: &'a Expr, op: &str) -> Option<(&'a Expr, &'a Expr)> {
        match &e.kind {
            Kind::Binary(x, tag, y) if tag == op => Some((x, y)),
            _ => None,
        }
    }
    let (Stmt::Let(d, true, initial), [Stmt::Set(dst, next)]) = (prev, body) else {
        return None;
    };
    let (bound, test) = binary(cond, "&&")?;
    let (square, limit) = binary(bound, "<=")?;
    let (a, b) = binary(square, "*")?;
    let (rem, zero) = binary(test, "!=")?;
    let (value, divisor) = binary(rem, "%")?;
    let (base, stride) = binary(next, "+")?;
    let (Kind::Int(2..=8), Kind::Var(n), Kind::Int(1..=2_147_483_647)) =
        (&initial.kind, &limit.kind, &stride.kind)
    else {
        return None;
    };
    if dst != d
        || n == d
        || !binding(value, n)
        || !matches!(zero.kind, Kind::Int(0))
        || ![a, b, divisor, base].iter().all(|e| binding(e, d))
    {
        return None;
    }
    Some(format!(
        "v_{d}=divisor_scan(v_{n},v_{d},{},{},{});",
        expr(stride),
        square.at.line,
        square.at.column
    ))
}

// A fresh integer histogram with a bounded remainder key can accumulate
// into slots and materialize its sorted map once. Include *both* signs:
// Krygo's remainder follows the dividend. The bound caps scratch space
// independently of the loop length. No input may observe the partial map.
pub(super) fn dense(prev: &Stmt, stmt: &Stmt) -> Option<String> {
    use super::lists::arithmetic;
    let (Stmt::Let(name, true, empty), Stmt::For(i, lo, Some(hi), body)) = (prev, stmt) else {
        return None;
    };
    if !matches!(&empty.kind,Kind::Map(xs) if xs.is_empty()) || !arithmetic(lo) || !arithmetic(hi) {
        return None;
    }
    let (Stmt::Set(dst, update), locals) = body.split_last()? else {
        return None;
    };
    let Kind::Op(Op::Put, args) = &update.kind else {
        return None;
    };
    let (default, op, rhs) = map_update(name, args)?;
    if dst != name || !binding(&args[0], name) || !arithmetic(default) || !arithmetic(rhs) {
        return None;
    }
    let mut bound = None;
    let mut defs = String::new();
    for stmt in locals {
        let Stmt::Let(n, false, e) = stmt else {
            return None;
        };
        if !arithmetic(e) {
            return None;
        }
        if binding(&args[1], n) {
            let Kind::Binary(_, op, m) = &e.kind else {
                return None;
            };
            let Kind::Int(width @ 1..=4096) = m.kind else {
                return None;
            };
            if op != "%" {
                return None;
            }
            bound = Some(width - 1);
        }
        writeln!(defs, "let v_{n}={};", expr(e)).unwrap();
    }
    let offset = bound?;
    let at = args[2].at;
    Some(format!(
        "{{
        let mut bins=vec![None; {}];
        for v_{i} in ({})..({}) {{
            {defs}
            let k=({} + {offset}) as usize;
            let fallback={};
            let rhs={};
            let slot=bins[k].get_or_insert(fallback);
            *slot=integer(slot.checked_{}(rhs),{},{});
        }}
        for (i,entry) in bins.into_iter().enumerate() {{
            if let Some(value)=entry {{v_{name}.insert(i as i64 - {offset}, value);}}
        }}
    }}",
        2 * offset + 1,
        expr(lo),
        expr(hi),
        expr(&args[1]),
        expr(default),
        expr(rhs),
        checked_op(op),
        at.line,
        at.column
    ))
}

// Consume a split once, without allocating a Vec or copying unused
// fields. Only fuse consecutive, in-order reads with literal fallbacks.
// Unknown uses, including an escaping list, keep the ordinary split.
pub(super) fn columns(name: &str, init: &Expr, rest: &[Stmt]) -> Option<(usize, String)> {
    let Kind::Op(Op::Split, args) = &init.kind else {
        return None;
    };
    let Kind::Text(separator) = &args[1].kind else {
        return None;
    };
    if rest.len() > 16 {
        return None;
    }
    let (owner, input) = match &args[0].kind {
        Kind::Var(n) => (n, format!("v_{n}")),
        Kind::Op(Op::Trim, x) => {
            let Kind::Var(n) = &x[0].kind else {
                return None;
            };
            (n, format!("(v_{n}).trim()"))
        }
        _ => return None,
    };
    let sep = match separator.chars().next() {
        Some(c) if c.len_utf8() == separator.len() => format!("{c:?}"),
        _ => format!("{separator:?}"),
    };
    let mut code = format!("let mut fields={input}.split({sep});\n");
    let mut count = 0;
    for stmt in rest {
        let Stmt::Let(n, false, e) = stmt else { break };
        let (field, action) = match &e.kind {
            Kind::Op(Op::Standard(op @ ("text_upper" | "text_lower")), x) => (&x[0], *op),
            Kind::Op(Op::UnwrapOr, x) if matches!(x[1].kind, Kind::Int(_)) => {
                let Kind::Op(Op::ParseInt, parse) = &x[0].kind else {
                    break;
                };
                (&parse[0], "parse")
            }
            _ => (e, "borrow"),
        };
        let Kind::Op(Op::UnwrapOr, reads) = &field.kind else {
            break;
        };
        let (Kind::Op(Op::Get, get), Kind::Text(default)) = (&reads[0].kind, &reads[1].kind) else {
            break;
        };
        if !binding(&get[0], name) || !matches!(get[1].kind,Kind::Int(i) if i == count as i64) {
            break;
        }
        let read = format!("fields.next().unwrap_or({default:?})");
        let value = match action {
            "parse" => {
                let Kind::Op(_, x) = &e.kind else {
                    unreachable!()
                };
                format!("{read}.parse::<i64>().unwrap_or({})", expr(&x[1]))
            }
            "borrow" => read,
            _ => format!("rt.{action}({read})"),
        };
        writeln!(code, "let v_{n}={value};").unwrap();
        count += 1;
    }
    fn done(rest: &[Stmt], name: &str) -> bool {
        rest.iter().all(|s| match s {
            Stmt::Let(_, _, e) | Stmt::Eval(e) | Stmt::Return(e) => independent(e, name, name),
            Stmt::If(c, a, b) => independent(c, name, name) && done(a, name) && done(b, name),
            _ => false,
        })
    }
    // Slices must stay valid until their last read. In particular, the
    // return expression may move the original string into a collection.
    let tail = &rest[count..];
    (count != 0 && done(tail, name) && done(tail, owner)).then_some((count, code))
}

// The trimmed result must be the only use of the temporary. A literal
// list evaluates each element once, in order, before the separator.
pub(super) fn trimmed_join(name: &str, init: &Expr, rest: &[Stmt]) -> Option<String> {
    let Kind::Op(Op::Standard("text_join"), join) = &init.kind else {
        return None;
    };
    let [Stmt::Return(ret)] = rest else {
        return None;
    };
    let Kind::Op(Op::Trim, args) = &ret.kind else {
        return None;
    };
    let Kind::Items(xs) = &join[0].kind else {
        return None;
    };
    if xs.len() < 2 || !binding(&args[0], name) {
        return None;
    }
    let parts = xs.iter().map(super::borrow).collect::<Vec<_>>().join(",");
    Some(format!(
        "trimmed_join(&mut [{parts}],{})",
        super::borrow(&join[1])
    ))
}

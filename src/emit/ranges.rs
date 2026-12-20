//! Small range proofs for zero-based loops. Only generate unchecked
//! arithmetic after proving every intermediate fits in Krygo's signed Int.
use super::{block, expr, lists};
use crate::ir::*;

// Return the expression and an inclusive upper bound. All operands are
// nonnegative. Reject calls, captured variables and possibly failing ops.
fn bounded(e: &Expr, index: &str, last: i64, init: &mut String) -> Option<(String, i64)> {
    match &e.kind {
        Kind::Int(n @ 0..) => Some((format!("{n}u64"), *n)),
        Kind::Var(n) if n == index => Some((format!("(v_{n} as u64)"), last)),
        Kind::Binary(a, op, b) => {
            let (x, max_x) = bounded(a, index, last, init)?;
            let (y, max_y) = bounded(b, index, last, init)?;
            match op.as_str() {
                "+" => Some((
                    format!("({x}).wrapping_add({y})"),
                    max_x.checked_add(max_y)?,
                )),
                "*" => Some((
                    format!("({x}).wrapping_mul({y})"),
                    max_x.checked_mul(max_y)?,
                )),
                "%" if matches!(b.kind, Kind::Int(1..)) => {
                    let upper = max_x.min(max_y - 1);
                    // For i*k % m, carry the residue by adding k % m.
                    // The product above must still pass its original bound.
                    if let Some(stride) = stride(a, index, max_y) {
                        // Both addends are below m, so the sum fits u32
                        // and at most one subtraction is needed.
                        let r = format!("residue_{}", init.len());
                        init.push_str(&format!("let mut {r}=0u32;"));
                        return Some((
                            format!(
                                "{{let prior={r}; {r}+={stride};
                              if {r}>={max_y} {{ {r}-={max_y}; }} prior as u64}}"
                            ),
                            upper,
                        ));
                    }
                    Some((format!("({x} % {y})"), upper))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn stride(e: &Expr, index: &str, modulus: i64) -> Option<i64> {
    let Kind::Binary(base, op, rhs) = &e.kind else {
        return None;
    };
    let Kind::Int(k) = rhs.kind else {
        return None;
    };
    (op == "*" && lists::binding(base, index) && modulus <= i64::from(i32::MAX))
        .then(|| k % modulus)
}

// Stream a fresh list into the existing snapshot reduction. Delaying an
// append past an update is only legal if the entire producer is total.
pub(super) fn producer(functions: &[Function], call: &Expr) -> Option<String> {
    let Kind::Call(name, _, args) = &call.kind else {
        return None;
    };
    // A Vec<i64> of this size fits even a 32-bit isize.
    const MAX_ITEMS: i64 = i32::MAX as i64 / 8;
    let [Expr {
        kind: Kind::Int(count @ 1..=MAX_ITEMS),
        ..
    }] = args.as_slice()
    else {
        return None;
    };
    let f = functions.iter().find(|f| f.sig.name == *name)?;
    let [(param, Ty::Int)] = f.sig.params.as_slice() else {
        return None;
    };
    let [Stmt::Let(list, true, init), Stmt::For(i, lo, Some(hi), body), Stmt::Return(ret)] =
        f.body.as_slice()
    else {
        return None;
    };
    let (dst, item) = lists::append(body)?;
    if !f.sig.generics.is_empty()
        || !f.sig.effects.is_empty()
        || !matches!(&init.kind, Kind::Items(xs) if xs.is_empty())
        || !matches!(lo.kind, Kind::Int(0))
        || !lists::binding(hi, param)
        || list != dst
        || !lists::binding(ret, list)
    {
        return None;
    }
    let mut setup = String::new();
    let (value, _) = bounded(item, i, count - 1, &mut setup)?;
    Some(format!(
        "{{{setup} (0i64..{count}).map(move |v_{i}| ({value}) as i64)}}"
    ))
}

// An append immediately followed by summing the last item becomes
// Some(item) and an unwrap after list scalar replacement. Keep the final
// Option observable and exclude eager defaults with effects or failures.
fn sum(i: &str, body: &[Stmt]) -> Option<(String, String)> {
    let [Stmt::Set(slot, some), Stmt::Set(acc, sum)] = body else {
        return None;
    };
    let (Kind::Variant(tag, items), Kind::Binary(a, op, b)) = (&some.kind, &sum.kind) else {
        return None;
    };
    let Kind::Op(Op::UnwrapOr, args) = &b.kind else {
        return None;
    };
    if tag != "Some"
        || some.ty != Ty::option(Ty::Int)
        || op != "+"
        || !lists::binding(a, acc)
        || !lists::binding(&args[0], slot)
        || !matches!(args[1].kind, Kind::Int(_))
    {
        return None;
    }
    let limit = i64::from(i32::MAX);
    let mut setup = String::new();
    let (item, max) = bounded(items.first()?, i, limit - 1, &mut setup)?;
    let initial = i64::MAX - max.checked_mul(limit)?;
    Some((
        format!("end <= {limit} && v_{acc} <= {initial}"),
        format!(
            "{setup} for v_{i} in 0i64..end {{ let item = ({item}) as i64;
                 v_{slot} = Some(item);
                 v_{acc} = v_{acc}.wrapping_add(item); }}"
        ),
    ))
}

// The suffix may read the state but cannot change it (including through
// a match expression). Keep the duplicated fallback small.
fn preserves(stmts: &[Stmt], state: &str, depth: usize) -> bool {
    match stmts {
        [] => true,
        [Stmt::Set(n, rhs)] => n != state && lists::arithmetic(rhs),
        [Stmt::If(c, a, b)] if depth > 0 => {
            matches!(&c.kind, Kind::Binary(x, _, y) if lists::arithmetic(x) && lists::arithmetic(y))
                && preserves(a, state, depth - 1)
                && preserves(b, state, depth - 1)
        }
        _ => false,
    }
}

// Once x is in [0,m), (x*k+i)%m stays there. Check the largest
// multiply-add once on entry, not the dividend on each iteration.
fn recurrence(i: &str, body: &[Stmt]) -> Option<(String, String)> {
    let [Stmt::Set(x, rhs), rest @ ..] = body else {
        return None;
    };
    let Kind::Binary(add, rem, modulus) = &rhs.kind else {
        return None;
    };
    let Kind::Binary(mul, plus, counter) = &add.kind else {
        return None;
    };
    let Kind::Binary(state, times, factor) = &mul.kind else {
        return None;
    };
    let (Kind::Int(k @ 1..=4_294_967_295), Kind::Int(m @ 1..=4_294_967_295)) =
        (&factor.kind, &modulus.kind)
    else {
        return None;
    };
    if rem != "%"
        || plus != "+"
        || times != "*"
        || !lists::binding(state, x)
        || !lists::binding(counter, i)
        || !preserves(rest, x, 3)
    {
        return None;
    }
    let remaining = u32::MAX.checked_sub((*k as u32).checked_mul(*m as u32 - 1)?)?;
    Some((
        format!(
            "end <= {} && (v_{x} as u64) < {m}",
            i64::from(remaining) + 1
        ),
        format!(
            "for v_{i} in 0i64..end {{
                v_{x} = ((v_{x} as u32).wrapping_mul({k}).wrapping_add(v_{i} as u32) % {m}) as i64; {}
            }}",
            block(rest)
        ),
    ))
}

pub(super) fn guarded(i: &str, first: &Expr, last: &Expr, body: &[Stmt]) -> Option<String> {
    if !matches!(first.kind, Kind::Int(0)) {
        return None;
    }
    let (guard, fast) = sum(i, body).or_else(|| recurrence(i, body))?;
    Some(format!(
        "{{let end = {};
            if {guard} {{ {fast} }}
            else {{ for v_{i} in 0i64..end {} }}
        }}",
        expr(last),
        block(body)
    ))
}

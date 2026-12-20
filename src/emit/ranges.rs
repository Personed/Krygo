//! Small range proofs for zero-based loops. Only generate unchecked
//! arithmetic after proving every intermediate fits in Krygo's signed Int.
use super::{block, expr, lists};
use crate::ir::*;

// Return the expression and an inclusive upper bound. All operands are
// nonnegative. Reject calls, captured variables and possibly failing ops.
fn bounded(
    e: &Expr,
    index: &str,
    last: i64,
    lanes: i64,
    init: &mut String,
) -> Option<(String, i64)> {
    match &e.kind {
        Kind::Int(n @ 0..) => Some((format!("{n}u64"), *n)),
        Kind::Var(n) if n == index => Some((format!("(v_{n} as u64)"), last)),
        Kind::Binary(a, op, b) => {
            let (x, max_x) = bounded(a, index, last, lanes, init)?;
            let (y, max_y) = bounded(b, index, last, lanes, init)?;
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
                        // Lane j starts at j*k % m and advances by lanes*k % m.
                        let seeds: Vec<_> =
                            (0..lanes).map(|j| (j * stride % max_y) as u32).collect();
                        init.push_str(&format!("let mut {r}:[u32;{lanes}]={seeds:?};"));
                        let r = if lanes == 1 {
                            format!("{r}[0]")
                        } else {
                            format!("{r}[lane]")
                        };
                        let stride = lanes * stride % max_y;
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
    let (value, _) = bounded(item, i, count - 1, 1, &mut setup)?;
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
    // Independent residues let the host overlap consecutive updates.
    // Each subtotal is nonnegative and bounded by the same proof as
    // the full sum. Still assign the visible slot in source order.
    const LANES: i64 = 4;
    let limit = i64::from(i32::MAX);
    let mut setup = String::new();
    let (item, max) = bounded(items.first()?, i, limit - 1, LANES, &mut setup)?;
    let initial = i64::MAX - max.checked_mul(limit)?;
    Some((
        format!("end <= {limit} && v_{acc} <= {initial}"),
        format!(
            "{setup}
             let count=end.max(0) as usize;
             let mut sums=[0i64;{LANES}];
             let mut step=|base:usize,lane:usize| {{
                 let v_{i}=(base+lane) as i64;
                 let item=({item}) as i64;
                 v_{slot}=Some(item);
                 sums[lane]=sums[lane].wrapping_add(item);
             }};
             for group in 0..count/{LANES} {{
                 for lane in 0..{LANES} {{ step(group*{LANES},lane); }}
             }}
             for lane in 0..count%{LANES} {{ step(count-count%{LANES},lane); }}
             for sum in sums {{ v_{acc}=v_{acc}.wrapping_add(sum); }}"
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

// Once x is in [0,m), x[i+1] = (k*x[i]+i)%m stays there. Compute
// x[i+2] = (k²*x[i]+(k+1)*i+1)%m from x[i] while the suffix uses
// x[i+1]. This separates the even and odd dependency chains without
// reordering the suffix, even when it can fail or reads the index.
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
    // With k >= 1 the two-step numerator bounds the one-step one.
    // Prove both fit u32, including the entry product and the final
    // lookahead, which is computed but never observed by the program.
    let square = (*k as u32).checked_mul(*k as u32)?;
    let stride = *k as u32 + 1;
    let max_index = (u32::MAX - 1).checked_sub(square.checked_mul(*m as u32 - 1)?)? / stride;
    Some((
        format!("end <= {} && (v_{x} as u64) < {m}", max_index + 1),
        format!(
            "let mut ahead = (v_{x} as u32 * {k}) % {m};
            for v_{i} in 0i64..end {{
                let old = v_{x} as u32;
                v_{x} = ahead as i64;
                ahead = old.wrapping_mul({square})
                    .wrapping_add((v_{i} as u32).wrapping_mul({stride}))
                    .wrapping_add(1) % {m};
                {}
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

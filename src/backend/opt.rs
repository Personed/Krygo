//! Conservative scalar optimizations shared by ELF, objects and Wasm.
//! A failed checked operation is observable even if nobody uses its value.
use super::{Block, Func, Slot, Step};

pub(super) fn optimize(f: &mut Func) {
    let mut known = vec![None; f.slots];
    f.body = fold(std::mem::take(&mut f.body), &mut known);
    let mut reads = vec![0; f.slots];
    count_reads(&f.body, &mut reads, 1);
    prune(&mut f.body, &reads);
}

fn calc(op: &str, l: i64, r: i64) -> Option<i64> {
    Some(match op {
        "+" => l.checked_add(r)?,
        "-" => l.checked_sub(r)?,
        "*" => l.checked_mul(r)?,
        "/" => l.checked_div(r)?,
        "%" => l.checked_rem(r)?,
        "<" => i64::from(l < r),
        ">" => i64::from(l > r),
        "<=" => i64::from(l <= r),
        ">=" => i64::from(l >= r),
        "==" => i64::from(l == r),
        "!=" => i64::from(l != r),
        _ => return None,
    })
}

fn fold(body: Block, known: &mut [Option<i64>]) -> Block {
    let mut result = Vec::with_capacity(body.len());
    for step in body {
        let step = match step {
            Step::Const(d, x) => {
                known[d] = Some(x);
                step
            }
            Step::Copy(d, s) => {
                known[d] = known[s];
                known[d].map_or(step, |x| Step::Const(d, x))
            }
            Step::Calc(d, ref op, l, r) => {
                known[d] = known[l].zip(known[r]).and_then(|(a, b)| calc(op, a, b));
                known[d].map_or(step, |x| Step::Const(d, x))
            }
            Step::Call(Some(d), ..) => {
                known[d] = None;
                step
            }
            Step::Check(s) if known[s].is_some_and(|n| n != 0) => continue,
            Step::If(s, yes, no) => {
                if let Some(cond) = known[s] {
                    result.extend(fold(if cond != 0 { yes } else { no }, known));
                    continue;
                }
                let mut other = known.to_vec();
                let yes = fold(yes, known);
                let no = fold(no, &mut other);
                for (a, b) in known.iter_mut().zip(other) {
                    if *a != b {
                        *a = None;
                    }
                }
                Step::If(s, yes, no)
            }
            Step::Loop(check, s, body) => {
                // Back edges can change any mutable binding. Constants
                // produced by the check itself hold on entry to the body.
                known.fill(None);
                let check = fold(check, known);
                let body = fold(body, known);
                known.fill(None);
                Step::Loop(check, s, body)
            }
            _ => step,
        };
        result.push(step);
        if matches!(result.last(), Some(Step::Return(_))) {
            break;
        }
    }
    result
}

fn prune(body: &mut Block, reads: &[u64]) {
    body.retain_mut(|step| match step {
        Step::Const(d, _) | Step::Copy(d, _) => reads[*d] != 0,
        Step::If(_, a, b) | Step::Loop(a, _, b) => {
            prune(a, reads);
            prune(b, reads);
            true
        }
        _ => true,
    });
}

// Frequency estimate for register placement. Weights saturate for deep loops.
pub(super) fn count_reads(body: &Block, reads: &mut [u64], weight: u64) {
    let bump = |scores: &mut [u64], s: Slot, w: u64| scores[s] = scores[s].saturating_add(w);
    for step in body {
        match step {
            Step::Const(..) | Step::Text(..) | Step::Return(None) => (),
            Step::Copy(_, s) | Step::Return(Some(s)) | Step::Number(s) | Step::Check(s) => {
                bump(reads, *s, weight)
            }
            Step::Calc(_, _, l, r) => {
                bump(reads, *l, weight);
                bump(reads, *r, weight);
            }
            Step::Call(_, _, args) => {
                for &s in args {
                    bump(reads, s, weight);
                }
            }
            Step::If(s, a, b) => {
                bump(reads, *s, weight);
                count_reads(a, reads, weight);
                count_reads(b, reads, weight);
            }
            Step::Loop(check, s, b) => {
                let hot = weight.saturating_mul(8);
                count_reads(check, reads, hot);
                bump(reads, *s, hot);
                count_reads(b, reads, hot);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eliminates_constants_and_unreachable_calls_but_keeps_traps() {
        let mut f = Func {
            slots: 6,
            body: vec![
                Step::Const(0, 6),
                Step::Const(1, 7),
                Step::Calc(2, "*".into(), 0, 1),
                Step::If(2, vec![Step::Copy(3, 2)], vec![Step::Call(None, 5, vec![])]),
                Step::Const(4, 0),
                Step::Calc(5, "/".into(), 3, 4),
                Step::Return(Some(3)),
            ],
            ..Func::default()
        };
        optimize(&mut f);
        assert!(matches!(
            f.body.as_slice(),
            [
                Step::Const(3, 42),
                Step::Const(4, 0),
                Step::Calc(5, _, 3, 4),
                Step::Return(Some(3))
            ]
        ));
        assert_eq!(calc("*", i64::MAX, 2), None);
        assert_eq!(calc("%", i64::MIN, -1), None);
    }
    #[test]
    fn merges_both_paths_and_forgets_loop_carried_values() {
        let body = vec![
            Step::If(0, vec![Step::Const(1, 1)], vec![Step::Const(1, 2)]),
            Step::Copy(2, 1),
            Step::Const(1, 9),
            Step::Loop(vec![], 0, vec![Step::Copy(3, 1), Step::Const(1, 5)]),
            Step::Copy(4, 1),
        ];
        let out = fold(body, &mut [None; 5]);
        assert!(matches!(out[1], Step::Copy(2, 1)));
        assert!(matches!(&out[3],Step::Loop(_,_,b) if matches!(b[0],Step::Copy(3,1))));
        assert!(matches!(out[4], Step::Copy(4, 1)));
    }
}

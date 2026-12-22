//! Reduce binary64 remainder to operations shared by all direct backends.
//! Scaling by powers of two avoids the overflow and rounding of trunc(a/b)*b.
use super::{Block, Func, Step};

pub(super) fn expand_remainder(functions: &mut Vec<Func>) {
    fn rewrite(body: &mut Block, id: usize, used: &mut bool) {
        for step in body {
            match step {
                Step::Calc(d, op, x, y) if op == "f%" => {
                    *step = Step::Call(Some(*d), id, vec![*x, *y]);
                    *used = true;
                }
                Step::If(_, a, b) => {
                    rewrite(a, id, used);
                    rewrite(b, id, used);
                }
                Step::Loop(t, b) => {
                    for (a, _) in t {
                        rewrite(a, id, used)
                    }
                    rewrite(b, id, used)
                }
                _ => (),
            }
        }
    }
    let id = functions.len();
    let mut used = false;
    for f in functions.iter_mut() {
        rewrite(&mut f.body, id, &mut used);
    }
    if !used {
        return;
    }
    use Step::{Const, Copy, If, Loop, Return, Select};
    let c = |d, op: &str, a, b| Step::Calc(d, op.into(), a, b);
    let bits = |x: f64| x.to_bits() as i64;
    // 0,1 inputs. 2 zero, 3 sign, 4 magnitude, 5 divisor, 6 scaled
    // divisor, 7 next, 8 condition, 9 two, 10 NaN, 11 infinity.
    let invalid = || vec![Return(Some(10))];
    functions.push(Func {
        name: "$float_remainder".into(),
        params: 2,
        slots: 12,
        result: true,
        body: vec![
            Const(2, 0),
            Const(9, bits(2.0)),
            Const(10, bits(f64::NAN)),
            Const(11, bits(f64::INFINITY)),
            c(8, "f!=", 1, 1),
            If(8, invalid(), vec![]),
            c(8, "f==", 1, 2),
            If(8, invalid(), vec![]),
            c(3, "<", 0, 2),
            c(4, "fneg", 0, 0),
            Select(4, 3, 4, 0),
            c(8, "f>=", 4, 11),
            If(8, invalid(), vec![]),
            c(8, "<", 1, 2),
            c(5, "fneg", 1, 1),
            Select(5, 8, 5, 1),
            c(8, "f<", 4, 5),
            If(8, vec![Return(Some(0))], vec![]),
            Copy(6, 5),
            Loop(
                vec![(vec![c(7, "f*", 6, 9), c(8, "f<=", 7, 4)], 8)],
                vec![Copy(6, 7)],
            ),
            Loop(
                vec![(vec![c(8, "f>", 6, 5)], 8)],
                vec![
                    c(8, "f>=", 4, 6),
                    If(8, vec![c(4, "f-", 4, 6)], vec![]),
                    c(6, "f/", 6, 9),
                ],
            ),
            c(8, "f>=", 4, 5),
            If(8, vec![c(4, "f-", 4, 5)], vec![]),
            If(3, vec![c(4, "fneg", 4, 4)], vec![]),
            Return(Some(4)),
        ],
        ..Func::default()
    })
}

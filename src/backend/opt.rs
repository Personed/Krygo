//! Conservative scalar optimizations shared by all direct encoders.
//! A failed checked operation is observable even if nobody uses its value.
use super::{Block, Func, Slot, Step};

// Only inline short, straight-line helpers on loop edges. Keep the single
// evaluation of all arguments in the caller, including unused arguments.
// A bounded snapshot of eligible callees prevents recursive expansion.
struct Helper {
    params: usize,
    locals: usize,
    body: Block,
    result: Slot,
}
impl Helper {
    fn candidate(f: &Func) -> Option<Self> {
        let (Step::Return(Some(result)), body) = f.body.split_last()? else {
            return None;
        };
        if f.foreign
            || body.len() > 8
            || f.slots > 16
            || !body.iter().all(|step| match step {
                Step::Calc(d, _, _, _) | Step::Const(d, _) | Step::Copy(d, _) => *d >= f.params,
                _ => false,
            })
        {
            return None;
        }
        Some(Self {
            params: f.params,
            locals: f.slots - f.params,
            body: body.to_vec(),
            result: *result,
        })
    }
    fn expand(&self, slots: &mut usize, args: &[Slot], dst: Slot, out: &mut Block) {
        let base = *slots;
        *slots += self.locals;
        let map = |s: Slot| {
            if s < self.params {
                args[s]
            } else {
                base + s - self.params
            }
        };
        for step in &self.body {
            out.push(match *step {
                Step::Const(d, n) => Step::Const(map(d), n),
                Step::Copy(d, s) => Step::Copy(map(d), map(s)),
                Step::Calc(d, ref op, a, b) => Step::Calc(map(d), op.clone(), map(a), map(b)),
                _ => unreachable!(),
            });
        }
        // Write to the caller only after every read of its arguments.
        let value = map(self.result);
        match out.last_mut() {
            Some(Step::Calc(d, ..) | Step::Copy(d, _) | Step::Const(d, _))
                if value >= base && *d == value =>
            {
                *d = dst
            }
            _ if dst != value => out.push(Step::Copy(dst, value)),
            _ => {}
        }
    }
}
fn inline(
    body: &mut Block,
    hot: bool,
    helpers: &[Option<Helper>],
    slots: &mut usize,
    limit: usize,
) {
    let mut out = Vec::with_capacity(body.len());
    for mut step in std::mem::take(body) {
        match &mut step {
            Step::If(_, a, b) => {
                inline(a, hot, helpers, slots, limit);
                inline(b, hot, helpers, slots, limit);
            }
            Step::Loop(tests, b) => {
                for (a, _) in tests {
                    inline(a, true, helpers, slots, limit);
                }
                inline(b, true, helpers, slots, limit);
            }
            Step::Call(Some(dst), id, args) if hot => {
                if let Some(h) = &helpers[*id] {
                    if *slots + h.locals <= limit {
                        h.expand(slots, args, *dst, &mut out);
                        continue;
                    }
                }
            }
            _ => {}
        }
        out.push(step);
    }
    *body = out;
}

// A final self-call followed immediately by returning its result can jump
// to the beginning of the body. Snapshot arguments before any parameter is
// overwritten, including permutations such as f(n-1, b, a).
fn tail_loop(id: usize, f: &mut Func) {
    let [.., Step::Call(dst, callee, args), Step::Return(ret)] = f.body.as_slice() else {
        return;
    };
    if id != *callee || dst != ret || args.len() > 16 {
        return;
    }
    let args = args.clone();
    let mut repeat = std::mem::take(&mut f.body);
    repeat.truncate(repeat.len() - 2);
    let start = f.slots;
    for (i, &src) in args.iter().enumerate() {
        repeat.push(Step::Copy(start + i, src));
    }
    for i in 0..args.len() {
        repeat.push(Step::Copy(i, start + i));
    }
    let check = start + args.len();
    f.slots = check + 1;
    f.body.push(Step::Loop(
        vec![(vec![Step::Const(check, 1)], check)],
        repeat,
    ));
}

pub(super) fn optimize_calls(functions: &mut [Func]) {
    let helpers: Vec<_> = functions.iter().map(Helper::candidate).collect();
    for (id, f) in functions.iter_mut().enumerate() {
        tail_loop(id, f);
        let limit = f.slots + 128;
        inline(&mut f.body, false, &helpers, &mut f.slots, limit);
        optimize(f);
    }
}
fn optimize(f: &mut Func) {
    let mut known = vec![None; f.slots];
    f.body = fold(std::mem::take(&mut f.body), &mut known);
    let mut reads = vec![0; f.slots];
    // Removing a dead copy may make its inputs dead too. Bound the
    // work on adversarial copy chains, and never discard a possible trap.
    for _ in 0..4 {
        reads.fill(0);
        count_reads(&f.body, &mut reads, 1, 1);
        let mut changed = false;
        prune(&mut f.body, &reads, &mut changed);
        if !changed {
            break;
        }
    }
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
            Step::Select(d, test, a, b) => {
                known[d] = known[test].and_then(|c| known[if c != 0 { a } else { b }]);
                known[d].map_or(step, |x| Step::Const(d, x))
            }
            Step::Call(Some(d), ..) | Step::Load(d, ..) | Step::Address(d, _) => {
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
            Step::Loop(tests, body) => {
                // Back edges can change any mutable binding. Constants
                // produced by the check itself hold on entry to the body.
                known.fill(None);
                let tests = tests
                    .into_iter()
                    .map(|(check, s)| (fold(check, known), s))
                    .collect();
                let body = fold(body, known);
                known.fill(None);
                Step::Loop(tests, body)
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

fn prune(body: &mut Block, reads: &[u64], changed: &mut bool) {
    let before = body.len();
    body.retain_mut(|step| match step {
        Step::Const(d, _) | Step::Copy(d, _) | Step::Select(d, ..) => reads[*d] != 0,
        Step::Calc(d, op, ..)
            if matches!(
                op.as_str(),
                "==" | "!=" | "<" | "<=" | ">" | ">=" | "normalize"
            ) =>
        {
            reads[*d] != 0
        }
        Step::Loop(tests, b) => {
            for (check, _) in tests {
                prune(check, reads, changed);
            }
            prune(b, reads, changed);
            true
        }
        Step::If(_, a, b) => {
            prune(a, reads, changed);
            prune(b, reads, changed);
            !a.is_empty() || !b.is_empty()
        }
        _ => true,
    });
    *changed |= before != body.len();
}

// Leaf functions can keep hot slots in volatile registers. Output helpers
// are calls too. A failed check or arithmetic trap never returns.
pub(super) fn calls(body: &Block) -> bool {
    body.iter().any(|op| match op {
        Step::Call(..) | Step::Text(..) | Step::Number(..) | Step::Span(..) => true,
        Step::If(_, a, b) => calls(a) || calls(b),
        Step::Loop(tests, b) => tests.iter().any(|(a, _)| calls(a)) || calls(b),
        _ => false,
    })
}

// Scale 1 counts static uses for forwarding. Higher scales favor loops
// during register allocation. Weights saturate for deep loops.
pub(super) fn count_reads(body: &Block, reads: &mut [u64], weight: u64, scale: u64) {
    let bump = |scores: &mut [u64], s: Slot, w: u64| scores[s] = scores[s].saturating_add(w);
    for step in body {
        match step {
            Step::Const(..) | Step::Address(..) | Step::Text(..) | Step::Return(None) => (),
            Step::Copy(_, s)
            | Step::Return(Some(s))
            | Step::Number(s)
            | Step::Check(s)
            | Step::Load(_, s, _)
            | Step::Capacity(s) => bump(reads, *s, weight),
            Step::Select(_, s, l, r) => {
                bump(reads, *s, weight);
                bump(reads, *l, weight);
                bump(reads, *r, weight);
            }
            Step::Calc(_, _, l, r) | Step::Store(l, r, _) | Step::Span(l, r) => {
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
                count_reads(a, reads, weight, scale);
                count_reads(b, reads, weight, scale);
            }
            Step::Loop(tests, b) => {
                let hot = weight.saturating_mul(scale);
                for (check, s) in tests {
                    count_reads(check, reads, hot, scale);
                    bump(reads, *s, hot);
                }
                count_reads(b, reads, hot, scale);
            }
        }
    }
}

// Discover source-level dependencies before inlining. Keeping an
// inlined callee as an incremental dependency allows its unchanged callers
// to reuse their cached bodies without changing function numbering.
pub(super) fn reachable(functions: &[Func]) -> Vec<bool> {
    fn calls(body: &Block, work: &mut Vec<usize>) {
        for step in body {
            match step {
                Step::Call(_, id, _) => work.push(*id),
                Step::If(_, y, n) => {
                    calls(y, work);
                    calls(n, work);
                }
                Step::Loop(tests, b) => {
                    for (t, _) in tests {
                        calls(t, work);
                    }
                    calls(b, work);
                }
                _ => {}
            }
        }
    }
    let mut work: Vec<_> = functions
        .iter()
        .enumerate()
        .filter_map(|(i, f)| (f.export || f.foreign).then_some(i))
        .collect();
    let mut seen = vec![false; functions.len()];
    while let Some(i) = work.pop() {
        if !std::mem::replace(&mut seen[i], true) {
            calls(&functions[i].body, &mut work)
        }
    }
    seen
}

pub(super) fn discard_unused(unit: &mut super::Unit, keep: &[bool]) {
    if keep.iter().all(|v| *v) {
        return;
    }
    let mut id = vec![0; keep.len()];
    let mut functions = Vec::new();
    for (index, f) in std::mem::take(&mut unit.functions).into_iter().enumerate() {
        if keep[index] {
            id[index] = functions.len();
            functions.push(f);
        }
    }
    unit.entry = unit.entry.map(|n| id[n]);
    unit.console = false;
    unit.numbers = false;
    unit.arena = false;
    // Literal addresses may also be shared by many surviving functions.
    // Rebuild the section in first-use order and preserve alignment.
    struct Layout<'a> {
        id: &'a [usize],
        unit: &'a mut super::Unit,
        text: Vec<u8>,
        offsets: std::collections::HashMap<usize, usize>,
    }
    impl Layout<'_> {
        fn fix(&mut self, body: &mut Block) {
            use super::Address;
            for step in body {
                match step {
                    Step::Call(_, i, _) => *i = self.id[*i],
                    Step::If(_, a, b) => {
                        self.fix(a);
                        self.fix(b)
                    }
                    Step::Loop(tests, b) => {
                        for (t, _) in tests {
                            self.fix(t)
                        }
                        self.fix(b)
                    }
                    Step::Address(_, Address::Arena) | Step::Capacity(_) => self.unit.arena = true,
                    Step::Span(..) => self.unit.console = true,
                    Step::Number(_) => self.unit.numbers = true,
                    Step::Address(_, Address::Literal(old)) => {
                        let previous = *old;
                        *old = *self.offsets.entry(previous).or_insert_with(|| {
                            let bytes = u64::from_le_bytes(
                                self.text[previous..previous + 8].try_into().unwrap(),
                            ) as usize;
                            let at = self.unit.text.len().next_multiple_of(8);
                            self.unit.text.resize(at, 0);
                            self.unit
                                .text
                                .extend_from_slice(&self.text[previous..previous + 24 + bytes]);
                            at
                        });
                    }
                    Step::Text(start, n) => {
                        self.unit.console = true;
                        let bytes = &self.text[*start..*start + *n];
                        *start = self.unit.text.len();
                        self.unit.text.extend_from_slice(bytes);
                    }
                    _ => {}
                }
            }
        }
    }
    let text = std::mem::take(&mut unit.text);
    let mut layout = Layout {
        id: &id,
        unit,
        text,
        offsets: Default::default(),
    };
    for f in &mut functions {
        layout.fix(&mut f.body)
    }
    unit.functions = functions;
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
            Step::Loop(vec![(vec![], 0)], vec![Step::Copy(3, 1), Step::Const(1, 5)]),
            Step::Copy(4, 1),
        ];
        let out = fold(body, &mut [None; 5]);
        assert!(matches!(out[1], Step::Copy(2, 1)));
        assert!(matches!(&out[3],Step::Loop(_,b) if matches!(b[0],Step::Copy(3,1))));
        assert!(matches!(out[4], Step::Copy(4, 1)));
    }
}

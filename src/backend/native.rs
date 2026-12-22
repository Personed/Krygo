//! Decide which scalar slots actually need a register or a frame location.
//! Shared by the PE, ELF and Mach-O encoders.
use super::*;
use std::collections::BTreeMap;

#[derive(Default, Clone, Copy, PartialEq)]
enum Value {
    #[default]
    Unwritten,
    Stored,
    Literal(i64),
    Flags,
    Result,
    PositiveCounter,
}

#[derive(Default)]
pub(super) struct Plan {
    values: Vec<Value>,
    hot: Vec<Slot>,
    preserve: usize,
}

impl Plan {
    pub fn new(f: &Func, leaf: bool) -> Self {
        let mut plan = Self {
            values: vec![Value::Unwritten; f.slots],
            hot: vec![],
            preserve: 0,
        };
        plan.values[..f.params].fill(Value::Stored);
        let mut reads = vec![0; f.slots];
        opt::count_reads(&f.body, &mut reads, 1, 1);
        plan.visit(&f.body, None, &reads);

        reads.fill(0);
        opt::count_reads(&f.body, &mut reads, 1, 8);
        // A loop-carried value incurs both reloads and stores. Prefer
        // eliminating both over an equally frequent load of an invariant.
        fn writes(body: &Block, weight: u64, scores: &mut [u64]) {
            for step in body {
                match step {
                    Step::Loop(tests, b) => {
                        let w = weight.saturating_mul(8);
                        for (t, _) in tests {
                            writes(t, w, scores)
                        }
                        writes(b, w, scores)
                    }
                    Step::If(_, y, n) => {
                        writes(y, weight, scores);
                        writes(n, weight, scores)
                    }
                    Step::Calc(d, ..)
                    | Step::Select(d, ..)
                    | Step::Load(d, ..)
                    | Step::Address(d, _)
                    | Step::Copy(d, _)
                    | Step::Call(Some(d), ..)
                    | Step::Const(d, _)
                        if weight > 1 && scores[*d] > 0 =>
                    {
                        scores[*d] = scores[*d].saturating_add(weight);
                    }
                    _ => (),
                }
            }
        }
        writes(&f.body, 1, &mut reads);
        plan.hot = (0..f.slots)
            .filter(|&s| {
                matches!(plan.values[s], Value::Stored | Value::PositiveCounter) && reads[s] > 0
            })
            .collect();
        plan.hot.sort_by_key(|&s| std::cmp::Reverse(reads[s]));
        plan.preserve = plan.hot.partition_point(|&s| leaf || reads[s] > 1);
        plan
    }

    // Rank by weighted cost first, then share a physical register across
    // disjoint intervals. A caller-saved register is also safe in a non-leaf
    // function when no call intervenes between first and last use.
    pub fn assign<T: From<u8> + Copy>(
        &self,
        f: &Func,
        volatile: &[T],
        preserved: &[T],
    ) -> (Vec<Option<T>>, Vec<(Slot, T)>) {
        let mut registers = self.registers();
        let mut saves = vec![];
        if self.hot.is_empty() {
            return (registers, saves);
        }
        let live = Liveness::new(f);
        let mut occupied = vec![BTreeMap::<usize, usize>::new(); volatile.len() + preserved.len()];
        for (rank, &slot) in self.hot.iter().enumerate() {
            let (start, end) = live.range[slot];
            let crosses = live.calls.partition_point(|&p| p < start)
                != live.calls.partition_point(|&p| p <= end);
            let first = if crosses { volatile.len() } else { 0 };
            for (index, used) in occupied.iter_mut().enumerate().skip(first) {
                if index >= volatile.len() && rank >= self.preserve {
                    break;
                }
                if used
                    .range(..=end)
                    .next_back()
                    .is_some_and(|(_, last)| *last >= start)
                {
                    continue;
                }
                let reg = if index < volatile.len() {
                    volatile[index]
                } else {
                    let reg = preserved[index - volatile.len()];
                    if used.is_empty() {
                        saves.push((slot, reg));
                    }
                    reg
                };
                used.insert(start, end);
                registers[slot] = Some(reg);
                break;
            }
        }
        (registers, saves)
    }

    // Parameters start defined. A second writer anywhere, even on a
    // different path, prevents literal, flag or result forwarding.
    fn visit(&mut self, body: &Block, test: Option<Slot>, reads: &[u64]) {
        for (i, step) in body.iter().enumerate() {
            let (d, value) = match step {
                Step::Const(d, n) => (*d, Value::Literal(*n)),
                Step::Calc(d, op, ..) => {
                    let next = match body.get(i + 1) {
                        Some(
                            Step::If(s, ..)
                            | Step::Check(s)
                            | Step::Capacity(s)
                            | Step::Select(_, s, ..),
                        ) => Some(*s),
                        None => test,
                        _ => None,
                    };
                    let flags = reads[*d] == 1
                        && next == Some(*d)
                        && matches!(op.as_str(), "==" | "!=" | "<" | "<=" | ">" | ">=");
                    (*d, if flags { Value::Flags } else { Value::Stored })
                }
                Step::Copy(d, _)
                | Step::Call(Some(d), ..)
                | Step::Select(d, ..)
                | Step::Load(d, ..)
                | Step::Address(d, _) => (*d, Value::Stored),
                Step::If(_, yes, no) => {
                    self.visit(yes, None, reads);
                    self.visit(no, None, reads);
                    continue;
                }
                Step::Loop(tests, repeat) => {
                    for (check, s) in tests {
                        self.visit(check, Some(*s), reads);
                    }
                    self.visit(repeat, None, reads);
                    continue;
                }
                _ => continue,
            };
            let previous = self.values[d];
            self.values[d] = if previous == Value::Unwritten {
                if value == Value::Stored
                    && reads[d] == 1
                    && matches!(step, Step::Calc(..) | Step::Call(..))
                    && consumes_result(body.get(i + 1), d)
                {
                    Value::Result
                } else {
                    value
                }
            } else if (previous == Value::PositiveCounter
                || matches!(previous, Value::Literal(n) if n > 0))
                && increments(&body[..i], step)
            {
                Value::PositiveCounter
            } else {
                Value::Stored
            };
        }
    }

    // RAX and x0 carry results to an immediate, single consumer. Make
    // this operand the left input so loading the other cannot clobber it.
    pub fn registers<T: From<u8>>(&self) -> Vec<Option<T>> {
        self.values
            .iter()
            .map(|v| (*v == Value::Result).then(|| T::from(0)))
            .collect()
    }
    pub fn operands(&self, l: Slot, r: Slot) -> (Slot, Slot) {
        if self.values[r] == Value::Result {
            (r, l)
        } else {
            (l, r)
        }
    }
    pub fn safe_divisor(&self, s: Slot) -> bool {
        self.values[s] == Value::PositiveCounter
            || matches!(self.values[s], Value::Literal(n) if n != 0 && n != -1)
    }

    pub fn literal(&self, slot: Slot) -> Option<i64> {
        if let Value::Literal(n) = self.values[slot] {
            Some(n)
        } else {
            None
        }
    }
    pub fn flags(&self, slot: Slot) -> bool {
        self.values[slot] == Value::Flags
    }

    // A common recursive base case can return the first argument before
    // creating a frame. Everything preceding the test must be a literal.
    pub fn early_return<'a>(&self, f: &'a Func) -> Option<(&'a str, i64, &'a [Step])> {
        let first = f
            .body
            .iter()
            .position(|step| !matches!(step, Step::Const(s, _) if self.literal(*s).is_some()))?;
        let [Step::Calc(d, op, 0, r), Step::If(test, yes, no), rest @ ..] = &f.body[first..] else {
            return None;
        };
        if f.params > 0
            && d == test
            && self.flags(*d)
            && no.is_empty()
            && matches!(yes.as_slice(), [Step::Return(Some(0))])
        {
            Some((op, self.literal(*r)?, rest))
        } else {
            None
        }
    }
}

// Parameters start live. Intervals crossing the entry of a loop span its
// entire back edge. Slots first defined inside a loop belong to one
// iteration, so disjoint temporaries can still share physical registers.
// A call's argument reads precede the clobber and its result follows.
struct Liveness {
    range: Vec<(usize, usize)>,
    calls: Vec<usize>,
    pos: usize,
    touches: Vec<Slot>,
}
impl Liveness {
    fn new(f: &Func) -> Self {
        let mut live = Self {
            range: vec![(usize::MAX, 0); f.slots],
            calls: vec![],
            pos: 0,
            touches: vec![],
        };
        live.range[..f.params].fill((0, 0));
        live.block(&f.body);
        live
    }
    fn touch(&mut self, s: Slot) {
        let (start, end) = &mut self.range[s];
        *start = (*start).min(self.pos);
        *end = self.pos;
        self.touches.push(s);
    }
    fn block(&mut self, b: &Block) {
        for step in b {
            self.pos += 1;
            match step {
                Step::Address(s, _)
                | Step::Const(s, _)
                | Step::Check(s)
                | Step::Capacity(s)
                | Step::Return(Some(s)) => self.touch(*s),
                Step::Copy(d, s) | Step::Store(d, s, _) | Step::Load(d, s, _) => {
                    self.touch(*d);
                    self.touch(*s);
                }
                Step::Calc(d, _, a, b) => {
                    self.touch(*d);
                    self.touch(*a);
                    self.touch(*b);
                }
                Step::Select(d, s, a, b) => {
                    self.touch(*d);
                    self.touch(*s);
                    self.touch(*a);
                    self.touch(*b);
                }
                Step::If(test, yes, no) => {
                    self.touch(*test);
                    self.block(yes);
                    self.block(no);
                }
                Step::Loop(tests, body) => {
                    let begin = self.pos;
                    let first = self.touches.len();
                    for (part, s) in tests {
                        self.block(part);
                        self.touch(*s);
                    }
                    self.block(body);
                    for &slot in &self.touches[first..] {
                        let (start, end) = &mut self.range[slot];
                        if *start < begin {
                            *end = self.pos;
                        }
                    }
                }
                Step::Call(..) | Step::Number(_) | Step::Text(..) | Step::Span(..) => {
                    match step {
                        Step::Call(_, _, args) => {
                            for &s in args {
                                self.touch(s);
                            }
                        }
                        Step::Number(s) => self.touch(*s),
                        Step::Span(p, n) => {
                            self.touch(*p);
                            self.touch(*n);
                        }
                        _ => (),
                    }
                    self.pos += 1;
                    self.calls.push(self.pos);
                    self.pos += 1;
                    if let Step::Call(Some(s), ..) = step {
                        self.touch(*s);
                    }
                }
                Step::Return(None) => (),
            }
        }
    }
}

// Forward only to the first argument or an arithmetic operand that can
// be consumed first. Checked addition and multiplication commute.
fn consumes_result(next: Option<&Step>, d: Slot) -> bool {
    match next {
        Some(Step::Call(_, _, args)) => args.first() == Some(&d),
        Some(Step::Number(s) | Step::Return(Some(s))) => *s == d,
        Some(Step::Calc(_, op, l, r)) => *l == d || (*r == d && matches!(op.as_str(), "+" | "*")),
        _ => false,
    }
}

// A positive start followed exclusively by checked, nonnegative increments
// cannot reach 0 or -1. Overflow still traps on the increment itself.
fn increments(prefix: &[Step], step: &Step) -> bool {
    matches!((prefix.last(), step),
        (Some(Step::Const(c, n)), Step::Calc(d, op, l, r))
          if op == "+" && d == l && c == r && *n >= 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_single_use_values_reach_flags_or_the_result_register() {
        let f = Func {
            params: 1,
            slots: 6,
            body: vec![
                Step::Const(1, 7),
                Step::Calc(2, "<".into(), 0, 1),
                Step::Check(2),
                Step::Calc(3, "==".into(), 0, 1),
                Step::Check(3),
                Step::Check(3),
                Step::Call(Some(4), 0, vec![0]),
                Step::Calc(5, "-".into(), 0, 4),
                Step::Return(Some(5)),
            ],
            ..Func::default()
        };
        let plan = Plan::new(&f, false);
        assert!(plan.flags(2));
        assert!(!plan.flags(3));
        assert_eq!(plan.operands(0, 4), (0, 4));
        let regs = plan.registers::<u8>();
        assert_eq!((regs[4], regs[5]), (None, Some(0)));
    }

    #[test]
    fn disjoint_temporaries_share_registers_across_calls() {
        let f = Func {
            params: 1,
            slots: 3,
            body: vec![
                Step::Copy(1, 0),
                Step::Call(None, 1, vec![1]),
                Step::Copy(2, 0),
                Step::Check(2),
                Step::Return(Some(0)),
            ],
            ..Func::default()
        };
        let plan = Plan::new(&f, false);
        let (regs, saved) = plan.assign(&f, &[10u8], &[12u8]);
        assert_eq!(regs, vec![Some(12), Some(10), Some(10)]);
        assert_eq!(saved, vec![(0, 12)]);
    }

    #[test]
    fn loop_back_edges_protect_only_loop_carried_values_across_calls() {
        let f = Func {
            params: 1,
            slots: 2,
            body: vec![Step::Loop(
                vec![(vec![], 0)],
                vec![
                    Step::Copy(1, 0),
                    Step::Check(1),
                    Step::Call(None, 1, vec![]),
                ],
            )],
            ..Func::default()
        };
        let plan = Plan::new(&f, false);
        let (regs, _) = plan.assign(&f, &[10u8], &[12u8, 13u8]);
        assert_eq!(regs, vec![Some(12), Some(10)]);
    }

    #[test]
    fn every_write_must_preserve_a_positive_divisor() {
        let mut f = Func {
            params: 1,
            slots: 3,
            body: vec![
                Step::Const(1, 3),
                Step::Loop(
                    vec![(vec![], 0)],
                    vec![Step::Const(2, 2), Step::Calc(1, "+".into(), 1, 2)],
                ),
            ],
            ..Func::default()
        };
        let plan = Plan::new(&f, true);
        assert!(plan.safe_divisor(1));
        assert_eq!(plan.literal(1), None);
        assert!(!plan.safe_divisor(0));
        f.body.push(Step::If(0, vec![], vec![Step::Const(1, -1)]));
        assert!(!Plan::new(&f, true).safe_divisor(1));
    }
}

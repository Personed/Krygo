//! Runtime routines expressed in the same checked instruction set as user
//! code. Emit only the transitive closure of routines actually called.
//! All pointers stay internal. Lengths are bytes except for the explicit
//! scalar count on text and the element count on a sequence.
use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Routine {
    Allocate,
    Copy,
    Extend,
    Concat,
    Compare,
    Decimal,
    Parse,
    Append,
    Replace,
    Update,
}

pub(super) struct Runtime {
    pub enabled: bool,
    first: usize,
    pending: Vec<Routine>,
    literals: HashMap<String, usize>,
}

impl Runtime {
    pub fn new(enabled: bool, first: usize) -> Self {
        Self {
            enabled,
            first,
            pending: vec![],
            literals: HashMap::new(),
        }
    }
    pub fn emit(&mut self, unit: &mut Unit) {
        let mut index = 0;
        while index < self.pending.len() {
            let routine = self.pending[index];
            let params = match routine {
                Routine::Allocate | Routine::Decimal | Routine::Parse => 1,
                Routine::Concat | Routine::Compare | Routine::Append => 2,
                Routine::Copy | Routine::Replace | Routine::Update => 3,
                Routine::Extend => 4,
            };
            let mut f = Func {
                name: format!("$direct_{routine:?}"),
                params,
                slots: params,
                result: true,
                ..Func::default()
            };
            let mut b = Builder {
                unit,
                runtime: self,
                slots: &mut f.slots,
                out: &mut f.body,
            };
            let result = match routine {
                Routine::Allocate => b.allocate(),
                Routine::Copy => b.copy_bytes(),
                Routine::Extend => b.extend(),
                Routine::Concat => b.concat(),
                Routine::Compare => b.compare(),
                Routine::Decimal => b.decimal(),
                Routine::Parse => b.parse(),
                Routine::Append => b.append(),
                Routine::Replace => b.replace(false),
                Routine::Update => b.replace(true),
            };
            f.body.push(Step::Return(Some(result)));
            debug_assert_eq!(unit.functions.len(), self.first + index);
            unit.functions.push(f);
            index += 1;
        }
    }
}

pub(super) struct Builder<'a> {
    pub unit: &'a mut Unit,
    pub runtime: &'a mut Runtime,
    pub slots: &'a mut usize,
    pub out: &'a mut Block,
}

impl Builder<'_> {
    pub fn slot(&mut self) -> Slot {
        let slot = *self.slots;
        *self.slots += 1;
        slot
    }
    pub fn lit(&mut self, n: i64) -> Slot {
        let dst = self.slot();
        self.out.push(Step::Const(dst, n));
        dst
    }
    pub fn calc(&mut self, l: Slot, op: &str, r: Slot) -> Slot {
        let d = self.slot();
        self.out.push(Step::Calc(d, op.into(), l, r));
        d
    }
    fn offset(&mut self, p: Slot, n: i64) -> Slot {
        if n == 0 {
            return p;
        }
        let off = self.lit(n);
        self.calc(p, "+", off)
    }
    pub fn select(&mut self, test: Slot, yes: Slot, no: Slot) -> Slot {
        let d = self.slot();
        self.out.push(Step::Select(d, test, yes, no));
        d
    }
    fn load(&mut self, p: Slot, width: Width) -> Slot {
        let d = self.slot();
        self.out.push(Step::Load(d, p, width));
        d
    }
    pub fn word(&mut self, p: Slot, at: usize) -> Slot {
        let addr = self.offset(p, 8 * at as i64);
        self.load(addr, Width::Word)
    }
    pub fn write(&mut self, p: Slot, at: usize, v: Slot) {
        let addr = self.offset(p, 8 * at as i64);
        self.out.push(Step::Store(addr, v, Width::Word));
    }
    pub fn pack(&mut self, fields: &[Slot]) -> Slot {
        let size = self.lit(8 * fields.len().max(1) as i64);
        let p = self.call(Routine::Allocate, &[size]);
        for (i, &v) in fields.iter().enumerate() {
            self.write(p, i, v);
        }
        p
    }
    pub fn call(&mut self, routine: Routine, args: &[Slot]) -> Slot {
        let d = self.slot();
        let index = self
            .runtime
            .pending
            .iter()
            .position(|r| *r == routine)
            .unwrap_or_else(|| {
                self.runtime.pending.push(routine);
                self.runtime.pending.len() - 1
            });
        self.out.push(Step::Call(
            Some(d),
            self.runtime.first + index,
            args.to_vec(),
        ));
        d
    }
    fn block(&mut self, gen: impl FnOnce(&mut Self)) -> Block {
        let outer = std::mem::take(self.out);
        gen(self);
        std::mem::replace(self.out, outer)
    }
    fn when(&mut self, test: Slot, gen: impl FnOnce(&mut Self)) {
        let body = self.block(gen);
        self.out.push(Step::If(test, body, vec![]));
    }
    fn finish_if(&mut self, test: Slot, v: Slot) {
        self.when(test, |b| b.out.push(Step::Return(Some(v))));
    }
    fn repeat(&mut self, l: Slot, op: &str, r: Slot, gen: impl FnOnce(&mut Self)) {
        let d = self.slot();
        let body = self.block(gen);
        self.out.push(Step::Loop(
            vec![(vec![Step::Calc(d, op.into(), l, r)], d)],
            body,
        ));
    }
    fn change(&mut self, d: Slot, op: &str, v: Slot) {
        self.out.push(Step::Calc(d, op.into(), d, v));
    }

    // The first word is a byte count relative to the first usable word.
    // Check the new high-water mark before publishing any pointer.
    fn allocate(&mut self) -> Slot {
        self.unit.arena = true;
        let arena = self.slot();
        self.out.push(Step::Address(arena, Address::Arena));
        let used = self.word(arena, 0);
        let padded = self.offset(0, 7);
        let eight = self.lit(8);
        let words = self.calc(padded, "/", eight);
        let bytes = self.calc(words, "*", eight);
        let next = self.calc(used, "+", bytes);
        let limit = self.lit(ARENA_SIZE as i64 - 8);
        let fits = self.calc(next, "<=", limit);
        self.out.push(Step::Capacity(fits));
        self.write(arena, 0, next);
        let p = self.offset(arena, 8);
        self.calc(p, "+", used)
    }

    // Copy forward, including overlapping spans when moving towards zero.
    fn copy_bytes(&mut self) -> Slot {
        let i = self.lit(0);
        for (size, width) in [(8, Width::Word), (1, Width::Byte)] {
            let step = self.lit(size);
            let last = self.calc(2, "-", step);
            self.repeat(i, "<=", last, |b| {
                let from = b.calc(1, "+", i);
                let to = b.calc(0, "+", i);
                let chunk = b.load(from, width);
                b.out.push(Step::Store(to, chunk, width));
                b.change(i, "+", step);
            });
        }
        0
    }

    // A buffer contains initialized and reserved byte counts. Views retain
    // their own logical length. Only the longest view can extend a buffer,
    // so an append never changes bytes visible to any existing alias.
    // Arguments are buffer (0 for inline text), visible bytes, growth, source.
    fn extend(&mut self) -> Slot {
        let total = self.calc(1, "+", 2);
        self.when(0, |b| {
            let used = b.word(0, 0);
            let latest = b.calc(used, "==", 1);
            b.when(latest, |b| {
                let room = b.word(0, 1);
                let fits = b.calc(total, "<=", room);
                b.when(fits, |b| {
                    b.write(0, 0, total);
                    b.out.push(Step::Return(Some(0)));
                });
            });
        });
        let doubled = self.calc(total, "+", 1);
        let capacity = self.offset(doubled, 32);
        let size = self.offset(capacity, 16);
        let buffer = self.call(Routine::Allocate, &[size]);
        self.write(buffer, 0, total);
        self.write(buffer, 1, capacity);
        let data = self.offset(buffer, 16);
        self.call(Routine::Copy, &[data, 3, 1]);
        buffer
    }

    // Strings hold byte length, Unicode scalar count and a backing buffer
    // pointer. A zero buffer means inline, read-only UTF-8.
    pub fn string(&mut self, s: &str) -> Slot {
        let offset = *self.runtime.literals.entry(s.into()).or_insert_with(|| {
            let text = &mut self.unit.text;
            let at = text.len().next_multiple_of(8);
            text.resize(at, 0);
            text.extend((s.len() as u64).to_le_bytes());
            text.extend((s.chars().count() as u64).to_le_bytes());
            text.extend(0u64.to_le_bytes());
            text.extend(s.as_bytes());
            at
        });
        let dst = self.slot();
        self.out.push(Step::Address(dst, Address::Literal(offset)));
        dst
    }
    pub fn text_data(&mut self, text: Slot) -> Slot {
        let buffer = self.word(text, 2);
        let inline = self.offset(text, 24);
        let dynamic = self.offset(buffer, 16);
        self.select(buffer, dynamic, inline)
    }
    fn concat(&mut self) -> Slot {
        let a = self.word(0, 0);
        let b = self.word(1, 0);
        let zero = self.lit(0);
        let empty = self.calc(a, "==", zero);
        self.finish_if(empty, 1);
        let empty = self.calc(b, "==", zero);
        self.finish_if(empty, 0);
        let data = self.text_data(0);
        let old = self.word(0, 2);
        let buffer = self.call(Routine::Extend, &[old, a, b, data]);
        let start = self.offset(buffer, 16);
        let dest = self.calc(start, "+", a);
        let src = self.text_data(1);
        self.call(Routine::Copy, &[dest, src, b]);
        let bytes = self.calc(a, "+", b);
        let left = self.word(0, 1);
        let right = self.word(1, 1);
        let count = self.calc(left, "+", right);
        self.pack(&[bytes, count, buffer])
    }
    fn compare(&mut self) -> Slot {
        let n = self.word(0, 0);
        let m = self.word(1, 0);
        let shorter = self.calc(n, "<", m);
        let end = self.select(shorter, n, m);
        let a = self.text_data(0);
        let b = self.text_data(1);
        let i = self.lit(0);
        let one = self.lit(1);
        self.repeat(i, "<", end, |cx| {
            let x = cx.calc(a, "+", i);
            let y = cx.calc(b, "+", i);
            let left = cx.load(x, Width::Byte);
            let right = cx.load(y, Width::Byte);
            let diff = cx.calc(left, "-", right);
            cx.finish_if(diff, diff);
            cx.change(i, "+", one);
        });
        self.calc(n, "-", m)
    }
    // Accumulate digits from a nonpositive number so MIN remains representable.
    fn decimal(&mut self) -> Slot {
        let size = self.lit(48);
        let p = self.call(Routine::Allocate, &[size]);
        let zero = self.lit(0);
        let one = self.lit(1);
        let ten = self.lit(10);
        let ascii = self.lit(48);
        let negative = self.calc(0, "<", zero);
        let positive = self.calc(0, ">", zero);
        self.when(positive, |b| b.out.push(Step::Calc(0, "-".into(), zero, 0)));
        let cursor = self.offset(p, 48);
        let more = self.lit(1);
        self.repeat(more, "!=", zero, |b| {
            let digit = b.calc(0, "%", ten);
            let byte = b.calc(ascii, "-", digit);
            b.change(cursor, "-", one);
            b.out.push(Step::Store(cursor, byte, Width::Byte));
            b.change(0, "/", ten);
            b.out.push(Step::Copy(more, 0));
        });
        self.when(negative, |b| {
            b.change(cursor, "-", one);
            let minus = b.lit(45);
            b.out.push(Step::Store(cursor, minus, Width::Byte));
        });
        let end = self.offset(p, 48);
        let n = self.calc(end, "-", cursor);
        self.write(p, 0, n);
        self.write(p, 1, n);
        self.write(p, 2, zero);
        let dest = self.offset(p, 24);
        self.call(Routine::Copy, &[dest, cursor, n]);
        p
    }
    fn parse(&mut self) -> Slot {
        let zero = self.lit(0);
        let one = self.lit(1);
        let ten = self.lit(10);
        let error = self.string("invalid integer");
        let fail = self.pack(&[zero, error]);
        let n = self.word(0, 0);
        let empty = self.calc(n, "==", zero);
        self.finish_if(empty, fail);
        let start = self.text_data(0);
        let first = self.load(start, Width::Byte);
        let minus = self.lit(45);
        let plus = self.lit(43);
        let neg = self.calc(first, "==", minus);
        let pos = self.calc(first, "==", plus);
        let i = self.calc(neg, "+", pos);
        let missing = self.calc(i, "==", n);
        self.finish_if(missing, fail);
        let limit = self.lit(i64::MIN / 10);
        let last = self.offset(neg, 7);
        let value = self.lit(0);
        self.repeat(i, "<", n, |b| {
            let addr = b.calc(start, "+", i);
            let byte = b.load(addr, Width::Byte);
            let digit = b.offset(byte, -48);
            for (l, op, r) in [(digit, "<", zero), (digit, ">=", ten), (value, "<", limit)] {
                let bad = b.calc(l, op, r);
                b.finish_if(bad, fail);
            }
            let edge = b.calc(value, "==", limit);
            b.when(edge, |b| {
                let overflow = b.calc(digit, ">", last);
                b.finish_if(overflow, fail);
            });
            b.change(value, "*", ten);
            b.change(value, "-", digit);
            b.change(i, "+", one);
        });
        let invert = self.calc(neg, "==", zero);
        self.when(invert, |b| {
            b.out.push(Step::Calc(value, "-".into(), zero, value))
        });
        self.pack(&[one, value])
    }

    // A sequence view holds a length, a buffer of eight-byte slots, and
    // an exclusive-write flag. Only an assignment that has just detached
    // its buffer can set this flag. Publishing a view always clears it.
    pub fn sequence(&mut self, n: usize) -> Slot {
        let size = self.lit(16 + 8 * n as i64);
        let buffer = self.call(Routine::Allocate, &[size]);
        let bytes = self.lit(8 * n as i64);
        self.write(buffer, 0, bytes);
        self.write(buffer, 1, bytes);
        let count = self.lit(n as i64);
        let shared = self.lit(0);
        self.pack(&[count, buffer, shared])
    }
    fn item_address(&mut self, seq: Slot, index: Slot) -> Slot {
        let buffer = self.word(seq, 1);
        let start = self.offset(buffer, 16);
        let eight = self.lit(8);
        let offset = self.calc(index, "*", eight);
        self.calc(start, "+", offset)
    }
    pub fn item(&mut self, seq: Slot, index: Slot) -> Slot {
        let addr = self.item_address(seq, index);
        self.word(addr, 0)
    }
    pub fn fill(&mut self, seq: Slot, value: Slot) {
        let n = self.word(seq, 0);
        let index = self.lit(0);
        let one = self.lit(1);
        self.repeat(index, "<", n, |b| {
            let dest = b.item_address(seq, index);
            b.write(dest, 0, value);
            b.change(index, "+", one);
        });
    }
    fn valid(&mut self, seq: Slot, index: Slot) -> Slot {
        let n = self.word(seq, 0);
        let zero = self.lit(0);
        let nonnegative = self.calc(index, ">=", zero);
        let within = self.calc(index, "<", n);
        self.select(nonnegative, within, zero)
    }
    pub fn lookup(&mut self, seq: Slot, index: Slot) -> (Slot, Slot) {
        let valid = self.valid(seq, index);
        let value = self.lit(0);
        self.when(valid, |b| {
            let item = b.item(seq, index);
            b.out.push(Step::Copy(value, item));
        });
        (valid, value)
    }
    fn append(&mut self) -> Slot {
        let len = self.word(0, 0);
        let old = self.word(0, 1);
        let data = self.offset(old, 16);
        let eight = self.lit(8);
        let bytes = self.calc(len, "*", eight);
        let buffer = self.call(Routine::Extend, &[old, bytes, eight, data]);
        let dest = self.offset(buffer, 16);
        let end = self.calc(dest, "+", bytes);
        self.write(end, 0, 1);
        let n = self.offset(len, 1);
        let shared = self.lit(0);
        self.pack(&[n, buffer, shared])
    }
    fn replace(&mut self, assignment: bool) -> Slot {
        let valid = self.valid(0, 1);
        let value = self.lit(0);
        if assignment {
            let invalid = self.calc(valid, "==", value);
            self.finish_if(invalid, 0);
            let exclusive = self.word(0, 2);
            self.when(exclusive, |b| {
                let addr = b.item_address(0, 1);
                b.write(addr, 0, 2);
                b.out.push(Step::Return(Some(0)));
            });
        }
        self.when(valid, |b| {
            let n = b.word(0, 0);
            let old = b.word(0, 1);
            let src = b.offset(old, 16);
            let eight = b.lit(8);
            let bytes = b.calc(n, "*", eight);
            let size = b.offset(bytes, 16);
            let buffer = b.call(Routine::Allocate, &[size]);
            b.write(buffer, 0, bytes);
            b.write(buffer, 1, bytes);
            let dest = b.offset(buffer, 16);
            b.call(Routine::Copy, &[dest, src, bytes]);
            let exclusive = b.lit(i64::from(assignment));
            let updated = b.pack(&[n, buffer, exclusive]);
            let addr = b.item_address(updated, 1);
            b.write(addr, 0, 2);
            b.out.push(Step::Copy(value, updated));
        });
        if assignment {
            value
        } else {
            self.pack(&[valid, value])
        }
    }
}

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
    AppendPrivate,
    Replace,
    Update,
    Search(bool),
    Edit,
    Project,
    Trim,
    Slice,
    Split,
    Space,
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
                Routine::Allocate
                | Routine::Decimal
                | Routine::Parse
                | Routine::Trim
                | Routine::Space => 1,
                Routine::Concat
                | Routine::Compare
                | Routine::Append
                | Routine::AppendPrivate
                | Routine::Search(_)
                | Routine::Split
                | Routine::Project => 2,
                Routine::Copy | Routine::Replace | Routine::Update | Routine::Slice => 3,
                Routine::Extend => 4,
                Routine::Edit => 6,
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
                Routine::Append => b.append(false),
                Routine::AppendPrivate => b.append(true),
                Routine::Replace => b.replace(false),
                Routine::Update => b.replace(true),
                Routine::Search(text) => b.search_map(text),
                Routine::Edit => b.edit(),
                Routine::Project => b.project(),
                Routine::Trim => b.trim(),
                Routine::Slice => b.slice(),
                Routine::Split => b.split(),
                Routine::Space => b.space(),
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
    pub(super) fn offset(&mut self, p: Slot, n: i64) -> Slot {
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
    pub(super) fn load(&mut self, p: Slot, width: Width) -> Slot {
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
    pub(super) fn block(&mut self, gen: impl FnOnce(&mut Self)) -> Block {
        let outer = std::mem::take(self.out);
        gen(self);
        std::mem::replace(self.out, outer)
    }
    pub(super) fn when(&mut self, test: Slot, gen: impl FnOnce(&mut Self)) {
        let body = self.block(gen);
        self.out.push(Step::If(test, body, vec![]));
    }
    pub(super) fn finish_if(&mut self, test: Slot, v: Slot) {
        self.when(test, |b| b.out.push(Step::Return(Some(v))));
    }
    pub(super) fn repeat(&mut self, l: Slot, op: &str, r: Slot, gen: impl FnOnce(&mut Self)) {
        let d = self.slot();
        let body = self.block(gen);
        self.out.push(Step::Loop(
            vec![(vec![Step::Calc(d, op.into(), l, r)], d)],
            body,
        ));
    }
    pub(super) fn change(&mut self, d: Slot, op: &str, v: Slot) {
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
        let header = self.unit.header();
        let limit = self.lit(self.unit.arena_size as i64 - header);
        let fits = self.calc(next, "<=", limit);
        self.out.push(Step::Capacity(fits));
        if self.unit.wasm {
            let overhead = self.lit(header);
            self.calc(next, "reserve", overhead);
        }
        if self.unit.stats {
            let peak = self.word(arena, 1);
            let greater = self.calc(next, ">", peak);
            let high = self.select(greater, next, peak);
            self.write(arena, 1, high);
            let calls = self.word(arena, 2);
            let total = self.offset(calls, 1);
            self.write(arena, 2, total);
        }
        self.write(arena, 0, next);
        let p = self.offset(arena, header);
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
    pub(super) fn item_address(&mut self, seq: Slot, index: Slot) -> Slot {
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
    fn append(&mut self, assignment: bool) -> Slot {
        let len = self.word(0, 0);
        let old = self.word(0, 1);
        let data = self.offset(old, 16);
        let eight = self.lit(8);
        let bytes = self.calc(len, "*", eight);
        let private = self.word(0, 2);
        // Appending into spare capacity never overwrites the shared
        // prefix. A detached buffer can become private on reassignment.
        let buffer = self.call(Routine::Extend, &[old, bytes, eight, data]);
        let dest = self.offset(buffer, 16);
        let end = self.calc(dest, "+", bytes);
        self.write(end, 0, 1);
        let n = self.offset(len, 1);
        if assignment {
            self.when(private, |b| {
                b.write(0, 0, n);
                b.write(0, 1, buffer);
                b.out.push(Step::Return(Some(0)));
            });
        }
        let exclusive = if assignment {
            self.calc(old, "!=", buffer)
        } else {
            self.lit(0)
        };
        self.pack(&[n, buffer, exclusive])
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

impl Builder<'_> {
    // Input is always a valid scalar boundary. A leading byte in 0xC2,
    // 0xE1, 0xE2 or 0xE3 proves the continuation bytes we load exist.
    fn space(&mut self) -> Slot {
        let zero = self.lit(0);
        let one = self.lit(1);
        let head = self.load(0, Width::Byte);
        let nine = self.lit(9);
        let thirteen = self.lit(13);
        let space = self.lit(32);
        let lower = self.calc(head, ">=", nine);
        let upper = self.calc(head, "<=", thirteen);
        let tabs = self.calc(lower, "*", upper);
        self.finish_if(tabs, one);
        let ascii = self.calc(head, "==", space);
        self.finish_if(ascii, one);
        for (prefix, suffixes) in [
            (0xc2, &[0x85, 0xa0][..]), // NEL and no-break space
            (0xe1, &[0x9a80]),         // U+1680
            (
                0xe2,
                &[
                    0x8080, 0x8081, 0x8082, 0x8083, 0x8084, 0x8085, 0x8086, 0x8087, 0x8088, 0x8089,
                    0x808a, 0x80a8, 0x80a9, 0x80af, 0x819f,
                ],
            ),
            (0xe3, &[0x8080]), // U+3000
        ] {
            let byte = self.lit(prefix);
            let matches = self.calc(head, "==", byte);
            self.when(matches, |b| {
                let p = b.offset(0, 1);
                let mut v = b.load(p, Width::Byte);
                if prefix != 0xc2 {
                    let p = b.offset(0, 2);
                    let last = b.load(p, Width::Byte);
                    let radix = b.lit(256);
                    let high = b.calc(v, "*", radix);
                    v = b.calc(high, "+", last);
                }
                let width = b.lit(if prefix == 0xc2 { 2 } else { 3 });
                for &suffix in suffixes {
                    let c = b.lit(suffix);
                    let found = b.calc(v, "==", c);
                    b.finish_if(found, width);
                }
            });
        }
        zero
    }
    fn trim(&mut self) -> Slot {
        let n = self.word(0, 0);
        let count = self.word(0, 1);
        let src = self.text_data(0);
        let zero = self.lit(0);
        let one = self.lit(1);
        let first = self.lit(0);
        let end = self.slot();
        self.out.push(Step::Copy(end, n));
        let leading = self.lit(1);
        self.repeat(leading, "!=", zero, |b| {
            let empty = b.calc(first, "==", end);
            let blank = b.string("");
            b.finish_if(empty, blank);
            let p = b.calc(src, "+", first);
            let width = b.call(Routine::Space, &[p]);
            b.out.push(Step::Copy(leading, width));
            b.change(first, "+", width);
            let skip = b.calc(width, "!=", zero);
            b.change(count, "-", skip);
        });
        let trailing = self.lit(1);
        self.repeat(trailing, "!=", zero, |b| {
            let last = b.calc(end, "-", one);
            let skip = b.lit(1);
            b.repeat(skip, "!=", zero, |b| {
                let p = b.calc(src, "+", last);
                let byte = b.load(p, Width::Byte);
                let low = b.lit(128);
                let high = b.lit(192);
                let l = b.calc(byte, ">=", low);
                let h = b.calc(byte, "<", high);
                b.out.push(Step::Calc(skip, "*".into(), l, h));
                b.change(last, "-", skip);
            });
            let p = b.calc(src, "+", last);
            let width = b.call(Routine::Space, &[p]);
            b.out.push(Step::Copy(trailing, width));
            b.change(end, "-", width);
            let skip = b.calc(width, "!=", zero);
            b.change(count, "-", skip);
        });
        let len = self.calc(end, "-", first);
        let unchanged = self.calc(n, "==", len);
        self.finish_if(unchanged, 0);
        let from = self.calc(src, "+", first);
        self.call(Routine::Slice, &[from, len, count])
    }

    // Only strings escape this iteration. Copy their live bytes above the
    // current allocation frontier first. Then slide the contiguous copies
    // down to the mark. Literal and pre-loop handles remain untouched.
    pub fn compact_text(&mut self, arena: Slot, mark: Slot, threshold: Slot, roots: &[Slot]) {
        let used = self.word(arena, 0);
        let ready = self.calc(used, ">=", threshold);
        self.when(ready, |b| {
            let header = b.unit.header();
            let base = b.offset(arena, header);
            let start = b.calc(base, "+", mark);
            let end = b.calc(base, "+", used);
            let distance = b.calc(used, "-", mark);
            let mut required = b.lit(0);
            let mut copies = vec![];
            for &s in roots {
                let low = b.calc(s, ">=", start);
                let high = b.calc(s, "<", end);
                let live = b.calc(low, "*", high);
                let n = b.word(s, 0);
                let size = b.offset(n, 31); // header and worst-case alignment
                let size = b.calc(size, "*", live);
                required = b.calc(required, "+", size);
                copies.push((s, live, n));
            }
            // Skip if scratch space is tight or copying cannot recover
            // at least half the consumed region, e.g. a growing string.
            let limit = b.lit(b.unit.arena_size as i64 - header);
            let room = b.calc(limit, "-", used);
            let fits = b.calc(required, "<=", room);
            let twice = b.calc(required, "+", required);
            let useful = b.calc(twice, "<=", distance);
            let collect = b.calc(fits, "*", useful);
            b.when(collect, |b| {
                for (slot, live, n) in copies {
                    b.when(live, |b| {
                        let data = b.text_data(slot);
                        let chars = b.word(slot, 1);
                        let saved = b.call(Routine::Slice, &[data, n, chars]);
                        // Slice returns a static literal for an empty string.
                        b.out.push(Step::Copy(slot, saved));
                        b.when(n, |b| b.change(slot, "-", distance));
                    });
                }
                let top = b.word(arena, 0);
                let total = b.calc(top, "-", used);
                b.call(Routine::Copy, &[start, end, total]);
                let after = b.calc(mark, "+", total);
                b.write(arena, 0, after);
            });
            let current = b.word(arena, 0);
            let next = b.offset(current, 32768);
            b.out.push(Step::Copy(threshold, next));
        });
    }

    // Copy a complete scalar range so slices never retain the source.
    fn slice(&mut self) -> Slot {
        let zero = self.lit(0);
        let empty = self.calc(1, "==", zero);
        let blank = self.string("");
        self.finish_if(empty, blank);
        let size = self.offset(1, 24);
        let text = self.call(Routine::Allocate, &[size]);
        self.write(text, 0, 1);
        self.write(text, 1, 2);
        self.write(text, 2, zero);
        let to = self.offset(text, 24);
        self.call(Routine::Copy, &[to, 0, 1]);
        text
    }

    fn split(&mut self) -> Slot {
        let n = self.word(0, 0);
        let src = self.text_data(0);
        let sep = self.text_data(1);
        let len = self.word(1, 0);
        let zero = self.lit(0);
        let one = self.lit(1);
        let empty = self.calc(len, "==", zero);
        let parts = self.sequence(0);
        let first = self.lit(0);
        let end = self.lit(0);
        let count = self.lit(0);
        let emit = |b: &mut Self| {
            let start = b.calc(src, "+", first);
            let size = b.calc(end, "-", first);
            let piece = b.call(Routine::Slice, &[start, size, count]);
            let next = b.call(Routine::AppendPrivate, &[parts, piece]);
            b.out.push(Step::Copy(parts, next));
        };
        // With an empty separator, emit one item per Unicode scalar
        // surrounded by two empty items, including on empty input.
        self.when(empty, emit);
        self.repeat(end, "<", n, |b| {
            let p = b.calc(src, "+", end);
            let after = b.calc(end, "+", len);
            let fits = b.calc(after, "<=", n);
            let nonempty = b.calc(len, ">", zero);
            let found = b.calc(fits, "*", nonempty);
            b.when(found, |b| {
                let i = b.lit(0);
                b.repeat(i, "<", len, |b| {
                    let a = b.calc(p, "+", i);
                    let x = b.load(a, Width::Byte);
                    let c = b.calc(sep, "+", i);
                    let y = b.load(c, Width::Byte);
                    let different = b.calc(x, "!=", y);
                    b.when(different, |b| {
                        b.out.push(Step::Copy(found, zero));
                        b.out.push(Step::Copy(i, len));
                    });
                    b.change(i, "+", one);
                });
            });
            let hit = b.block(|b| {
                emit(b);
                b.out.push(Step::Copy(end, after));
                b.out.push(Step::Copy(first, end));
                b.out.push(Step::Copy(count, zero));
            });
            let miss = b.block(|b| {
                let head = b.load(p, Width::Byte);
                b.change(end, "+", one);
                for threshold in [0xc0, 0xe0, 0xf0] {
                    let byte = b.lit(threshold);
                    let extra = b.calc(head, ">=", byte);
                    b.change(end, "+", extra);
                }
                b.change(count, "+", one);
                b.when(empty, |b| {
                    emit(b);
                    b.out.push(Step::Copy(first, end));
                    b.out.push(Step::Copy(count, zero));
                });
            });
            b.out.push(Step::If(found, hit, miss));
        });
        emit(self);
        self.write(parts, 2, zero);
        parts
    }
}

// An opt-in wrapper reports successfully completed applications, including
// an early return from main. The normal ABI has no diagnostics overhead.
pub(super) fn statistics(unit: &mut Unit) {
    let entry = unit.entry.expect("entry point");
    unit.functions[entry].export = false;
    unit.functions[entry].name = "$application".into();
    let mut body = vec![
        Step::Call(None, entry, vec![]),
        Step::Address(0, Address::Arena),
    ];
    unit.console = true;
    unit.numbers = true;
    for (label, offset) in [("krygo direct: peak=", 8), (" allocations=", 16)] {
        body.push(Step::Text(unit.text.len(), label.len()));
        unit.text.extend(label.as_bytes());
        body.push(Step::Const(1, offset));
        body.push(Step::Calc(2, "+".into(), 0, 1));
        body.push(Step::Load(3, 2, Width::Word));
        body.push(Step::Number(3));
    }
    body.push(Step::Text(unit.text.len(), 1));
    unit.text.push(b'\n');
    unit.entry = Some(unit.functions.len());
    unit.functions.push(Func {
        name: "main".into(),
        export: true,
        slots: 4,
        body,
        ..Func::default()
    });
}

//! A map points to sorted (key, value) pairs in one allocation. An observed
//! view is immutable. Only a direct reassignment of the same binding may
//! retain private storage, and publishing that binding clears exclusivity.
use super::*;

impl Lower<'_> {
    pub(super) fn map_literal(
        &mut self,
        ty: &Ty,
        entries: &[(Expr, Expr)],
        out: &mut Block,
    ) -> Result<Slot> {
        let Ty::Map(key, _) = ty else { unreachable!() };
        let mut b = self.builder(out);
        let zero = b.lit(0);
        let capacity = b.lit(entries.len() as i64);
        let buffer = b.map_buffer(capacity);
        let private = b.lit(1);
        let mut map = b.pack(&[zero, buffer, private]);
        for (k, v) in entries {
            let k = self.value(k, out)?;
            let v = self.value(v, out)?;
            let mut b = self.builder(out);
            let pos = b.search(map, k, key);
            map = b.call(Routine::Edit, &[map, k, v, pos, private, private]);
        }
        self.builder(out).write(map, 2, zero);
        Ok(map)
    }

    pub(super) fn update_map(
        &mut self,
        name: &str,
        dest: Slot,
        e: &Expr,
        out: &mut Block,
    ) -> Result<bool> {
        let Kind::Op(Op::Put | Op::Remove, args) = &e.kind else {
            return Ok(false);
        };
        if !matches!(&args[0].kind,Kind::Var(n) if n == name) {
            return Ok(false);
        }
        let updated = self.edit_map(dest, args, Some(name), out)?;
        out.push(Step::Copy(dest, updated));
        Ok(true)
    }

    pub(super) fn change_map(&mut self, map: Slot, args: &[Expr], out: &mut Block) -> Result<Slot> {
        self.edit_map(map, args, None, out)
    }

    fn edit_map(
        &mut self,
        map: Slot,
        args: &[Expr],
        binding: Option<&str>,
        out: &mut Block,
    ) -> Result<Slot> {
        let key = self.value(&args[1], out)?;
        let update = match (binding, args.len()) {
            (Some(name), 3) => ir::map_update(name, args),
            _ => None,
        };
        let (value, pos) = if let Some((fallback, op, rhs)) = update {
            // The same pure key indexes the same map. Keep the position of
            // both hits and misses. The eager fallback and RHS can still
            // observe the old map or return early before the edit.
            let mut b = self.builder(out);
            let pos = b.search(map, key, &args[1].ty);
            let (found, old) = b.map_value_at(map, pos);
            let default = self.value(fallback, out)?;
            let left = self.builder(out).select(found, old, default);
            let right = self.value(rhs, out)?;
            (self.builder(out).calc(left, op, right), pos)
        } else {
            let value = if let Some(v) = args.get(2) {
                self.value(v, out)?
            } else {
                self.literal(0, out)
            };
            (value, self.builder(out).search(map, key, &args[1].ty))
        };
        let mut b = self.builder(out);
        let put = b.lit(i64::from(args.len() == 3));
        let private = b.lit(i64::from(binding.is_some()));
        Ok(b.call(Routine::Edit, &[map, key, value, pos, put, private]))
    }

    pub(super) fn map_equal(
        &mut self,
        key: &Ty,
        value: &Ty,
        left: Slot,
        right: Slot,
        out: &mut Block,
    ) -> Slot {
        let mut b = self.builder(out);
        let n = b.word(left, 0);
        let m = b.word(right, 0);
        let result = b.calc(n, "==", m);
        let i = b.lit(0);
        let one = b.lit(1);
        let more = b.slot();
        let mut body = vec![];
        for (item, ty) in [(false, key), (true, value)] {
            let mut b = self.builder(&mut body);
            let a = b.map_item(left, i, item);
            let z = b.map_item(right, i, item);
            let ok = self.equal(ty, a, z, &mut body);
            body.push(Step::Calc(result, "*".into(), result, ok));
        }
        body.push(Step::Calc(i, "+".into(), i, one));
        out.push(Step::Loop(
            vec![
                (vec![], result),
                (vec![Step::Calc(more, "<".into(), i, n)], more),
            ],
            body,
        ));
        result
    }
}

impl Builder<'_> {
    fn map_buffer(&mut self, capacity: Slot) -> Slot {
        let stride = self.lit(16);
        let bytes = self.calc(capacity, "*", stride);
        let size = self.offset(bytes, 8);
        let buffer = self.call(Routine::Allocate, &[size]);
        self.write(buffer, 0, capacity);
        buffer
    }
    fn pair(&mut self, buffer: Slot, index: Slot) -> Slot {
        let width = self.lit(16);
        let bytes = self.calc(index, "*", width);
        let start = self.offset(buffer, 8);
        self.calc(start, "+", bytes)
    }
    pub(super) fn map_item(&mut self, map: Slot, index: Slot, value: bool) -> Slot {
        let buffer = self.word(map, 1);
        let p = self.pair(buffer, index);
        self.word(p, usize::from(value))
    }
    fn search(&mut self, map: Slot, key: Slot, ty: &Ty) -> Slot {
        self.call(Routine::Search(*ty == Ty::Text), &[map, key])
    }
    pub(super) fn map_lookup(&mut self, map: Slot, key: Slot, ty: &Ty) -> (Slot, Slot) {
        let pos = self.search(map, key, ty);
        self.map_value_at(map, pos)
    }
    fn map_value_at(&mut self, map: Slot, pos: Slot) -> (Slot, Slot) {
        let value = self.lit(0);
        let found = self.calc(pos, ">=", value);
        self.when(found, |b| {
            let item = b.map_item(map, pos, true);
            b.out.push(Step::Copy(value, item));
        });
        (found, value)
    }
    pub(super) fn map_contains(&mut self, map: Slot, key: Slot, ty: &Ty) -> Slot {
        let pos = self.search(map, key, ty);
        let zero = self.lit(0);
        self.calc(pos, ">=", zero)
    }
    // Return the index on a hit, or -(insertion point + 1) on a miss.
    // Compare keys directly so MIN and MAX never overflow a subtraction.
    pub(super) fn search_map(&mut self, text: bool) -> Slot {
        let low = self.lit(0);
        let high = self.word(0, 0);
        let buffer = self.word(0, 1);
        let two = self.lit(2);
        self.repeat(low, "<", high, |b| {
            let sum = b.calc(low, "+", high);
            let mid = b.calc(sum, "/", two);
            let pair = b.pair(buffer, mid);
            let candidate = b.word(pair, 0);
            let (a, z) = if text {
                (b.call(Routine::Compare, &[candidate, 1]), b.lit(0))
            } else {
                (candidate, 1)
            };
            let equal = b.calc(a, "==", z);
            b.finish_if(equal, mid);
            let smaller = b.calc(a, "<", z);
            let yes = b.block(|b| {
                let next = b.offset(mid, 1);
                b.out.push(Step::Copy(low, next));
            });
            b.out
                .push(Step::If(smaller, yes, vec![Step::Copy(high, mid)]));
        });
        let minus = self.lit(-1);
        self.calc(minus, "-", low)
    }
    // Parameters are map, key, value, search result, put?, assignment?.
    pub(super) fn edit(&mut self) -> Slot {
        let zero = self.lit(0);
        let found = self.calc(3, ">=", zero);
        let nothing = self.calc(found, "+", 4);
        let nothing = self.calc(nothing, "==", zero);
        self.finish_if(nothing, 0);
        let minus = self.lit(-1);
        let missing = self.calc(minus, "-", 3);
        let at = self.select(found, 3, missing);
        let n = self.word(0, 0);
        let count = self.calc(n, "+", 4);
        let count = self.calc(count, "-", found);
        let old = self.word(0, 1);
        let exclusive = self.word(0, 2);
        let capacity = self.word(old, 0);
        let fits = self.calc(count, "<=", capacity);
        let reuse = self.calc(exclusive, "*", fits);
        let detach = self.calc(reuse, "==", zero);
        let buffer = self.slot();
        let result = self.slot();
        self.out.push(Step::Copy(buffer, old));
        self.out.push(Step::Copy(result, 0));
        self.when(detach, |b| {
            // Never copy surplus storage when detaching a shared snapshot.
            let two = b.lit(2);
            let growth = b.calc(count, "/", two);
            let grown = b.calc(count, "+", growth);
            let cap = b.offset(grown, 8);
            let new = b.map_buffer(cap);
            let src = b.offset(old, 8);
            let dst = b.offset(new, 8);
            let width = b.lit(16);
            let bytes = b.calc(n, "*", width);
            b.call(Routine::Copy, &[dst, src, bytes]);
            let view = b.pack(&[count, new, 5]);
            b.out.push(Step::Copy(buffer, new));
            b.out.push(Step::Copy(result, view));
        });
        self.write(result, 0, count);
        self.write(result, 2, 5);
        let target = self.pair(buffer, at);
        let stride = self.lit(16);
        let insert = self.block(|b| {
            let cursor = b.pair(buffer, n);
            let fresh = b.calc(found, "==", zero);
            b.when(fresh, |b| {
                b.repeat(cursor, ">", target, |b| {
                    let previous = b.calc(cursor, "-", stride);
                    let key = b.word(previous, 0);
                    let value = b.word(previous, 1);
                    b.write(cursor, 0, key);
                    b.write(cursor, 1, value);
                    b.out.push(Step::Copy(cursor, previous));
                });
            });
            b.write(target, 0, 1);
            b.write(target, 1, 2);
        });
        let remove = self.block(|b| {
            let next = b.offset(target, 16);
            let tail = b.calc(count, "-", at);
            let bytes = b.calc(tail, "*", stride);
            b.call(Routine::Copy, &[target, next, bytes]);
        });
        self.out.push(Step::If(4, insert, remove));
        result
    }
    // Gather sorted keys (0) or values (1) into a regular immutable list.
    pub(super) fn project(&mut self) -> Slot {
        let n = self.word(0, 0);
        let source = self.word(0, 1);
        let eight = self.lit(8);
        let bytes = self.calc(n, "*", eight);
        let size = self.offset(bytes, 16);
        let buf = self.call(Routine::Allocate, &[size]);
        self.write(buf, 0, bytes);
        self.write(buf, 1, bytes);
        let zero = self.lit(0);
        let view = self.pack(&[n, buf, zero]);
        let offset = self.calc(1, "*", eight);
        let i = self.lit(0);
        let one = self.lit(1);
        self.repeat(i, "<", n, |b| {
            let pair = b.pair(source, i);
            let addr = b.calc(pair, "+", offset);
            let item = b.word(addr, 0);
            let dest = b.item_address(view, i);
            b.write(dest, 0, item);
            b.change(i, "+", one);
        });
        view
    }
}

#[test]
fn direct_map_updates_search_once_only_for_matching_pure_keys() {
    let source = r#"
        fn key() -> Int uses Console { print(7) return 7 }
        fn main() uses Console {
            var m: Map<Int, Int> = {}
            let k = 7
            m = put(m, k, m[k].unwrap_or(1) + 2)
            m = put(m, 9, m[7].unwrap_or(0) + 1)
            m = put(m, key(), m[key()].unwrap_or(0) - 1)
        }
    "#;
    let (module, access) =
        crate::project::collect("main.kg", source, &[], &mut |_| unreachable!()).unwrap();
    let program = crate::check::validate(&module, access, Target::Application).unwrap();
    let unit = lower(&program, Target::Application, Backend::Native).unwrap();
    let mut searches = 0;
    let mut counts = vec![];
    for step in &unit.functions[unit.entry.unwrap()].body {
        if let Step::Call(_, id, _) = step {
            match unit.functions[*id].name.as_str() {
                "$direct_Search(false)" => searches += 1,
                "$direct_Edit" => counts.push(std::mem::take(&mut searches)),
                _ => {}
            }
        }
    }
    assert_eq!(counts, [1, 2, 2]);
}

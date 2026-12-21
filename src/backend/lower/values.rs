//! Lower aggregate operations to immutable handles. Constructors evaluate
//! their operands once in source order, then store fields in declaration order.
use super::*;

fn record<'a>(types: &'a [ir::Data], ty: &Ty) -> Option<&'a [(String, Ty)]> {
    let Ty::Named(name, args) = ty else {
        return None;
    };
    if !args.is_empty() {
        return None;
    }
    match &types.iter().find(|d| d.name == *name)?.shape {
        ir::Shape::Record(fields) => Some(fields),
        _ => None,
    }
}

pub(super) fn supported(types: &[ir::Data], ty: &Ty) -> bool {
    // Equality walks the same tree. Bound expansion even where multiple
    // fields reference the same record or a list introduces recursion.
    fn visit(types: &[ir::Data], ty: &Ty, depth: usize, budget: &mut usize) -> bool {
        if depth == 0 || *budget == 0 {
            return false;
        }
        *budget -= 1;
        let mut child = |t: &Ty| visit(types, t, depth - 1, budget);
        match ty {
            Ty::Int | Ty::Bool | Ty::Text => true,
            Ty::List(item) | Ty::Array(item, _) => child(item),
            Ty::Named(name, args) if name == "Option" || name == "Result" => args.iter().all(child),
            Ty::Named(..) => {
                record(types, ty).is_some_and(|fields| fields.iter().all(|(_, t)| child(t)))
            }
            _ => false,
        }
    }
    visit(types, ty, 64, &mut 1024)
}

impl Lower<'_> {
    fn formatted(&mut self, e: &Expr, out: &mut Block) -> Result<Slot> {
        let value = self.value(e, out)?;
        let mut b = self.builder(out);
        Ok(match e.ty {
            Ty::Text => value,
            Ty::Int => b.call(Routine::Decimal, &[value]),
            Ty::Bool => {
                let yes = b.string("true");
                let no = b.string("false");
                b.select(value, yes, no)
            }
            _ => return Err(unsupported(e.at, "this conversion to String")),
        })
    }

    // These receivers are only inspected. They cannot introduce an alias
    // to the outer sequence, so leave its exclusive-write flag alone.
    fn inspect(&mut self, e: &Expr, out: &mut Block) -> Result<Slot> {
        match &e.kind {
            Kind::Var(name) if e.ty.item().is_some() => self.var(name, e.at),
            _ => self.value(e, out),
        }
    }

    // Preserve the order of index and element evaluation. Either expression
    // can publish a reference to the old sequence before the write.
    pub(super) fn update_sequence(
        &mut self,
        name: &str,
        dest: Slot,
        e: &Expr,
        out: &mut Block,
    ) -> Result<bool> {
        let Kind::Op(Op::UnwrapOr, args) = &e.kind else {
            return Ok(false);
        };
        let Kind::Op(Op::Set, items) = &args[0].kind else {
            return Ok(false);
        };
        let same = |e: &Expr| matches!(&e.kind,Kind::Var(n) if n==name);
        if !same(&items[0]) || !same(&args[1]) {
            return Ok(false);
        }
        let index = self.value(&items[1], out)?;
        let value = self.value(&items[2], out)?;
        let updated = self
            .builder(out)
            .call(Routine::Update, &[dest, index, value]);
        out.push(Step::Copy(dest, updated));
        Ok(true)
    }

    fn lookup(&mut self, args: &[Expr], out: &mut Block) -> Result<(Slot, Slot)> {
        let seq = self.inspect(&args[0], out)?;
        let index = self.value(&args[1], out)?;
        Ok(self.builder(out).lookup(seq, index))
    }

    // Scalar arithmetic, calls, matches and ordinary variable references
    // still use the common lowering pass.
    pub(super) fn managed(&mut self, e: &Expr, out: &mut Block) -> Result<Option<Slot>> {
        Ok(Some(match &e.kind {
            Kind::Var(name) if e.ty.item().is_some() => {
                let view = self.var(name, e.at)?;
                let mut b = self.builder(out);
                let shared = b.lit(0);
                b.write(view, 2, shared);
                view
            }
            Kind::Text(text) => self.builder(out).string(text),
            Kind::Join(parts) => {
                let mut value = self.builder(out).string("");
                for part in parts {
                    let next = self.formatted(part, out)?;
                    value = self.builder(out).call(Routine::Concat, &[value, next]);
                }
                value
            }
            Kind::Binary(left, op, right) if left.ty == Ty::Text => {
                let a = self.value(left, out)?;
                let b = self.value(right, out)?;
                let mut code = self.builder(out);
                if op == "+" {
                    code.call(Routine::Concat, &[a, b])
                } else {
                    let cmp = code.call(Routine::Compare, &[a, b]);
                    let zero = code.lit(0);
                    code.calc(cmp, op, zero)
                }
            }
            Kind::Binary(left, op, right) if !scalar(&left.ty) => {
                let a = self.value(left, out)?;
                let b = self.value(right, out)?;
                let equal = self.equal(&left.ty, a, b, out);
                if op == "==" {
                    equal
                } else {
                    let zero = self.literal(0, out);
                    self.builder(out).calc(equal, "==", zero)
                }
            }
            Kind::Record(fields) => {
                let schema = record(self.types, &e.ty).expect("checked record");
                let mut values = vec![0; schema.len()];
                for (name, v) in fields {
                    let i = schema
                        .iter()
                        .position(|(n, _)| n == name)
                        .expect("checked field");
                    values[i] = self.value(v, out)?;
                }
                self.builder(out).pack(&values)
            }
            Kind::Field(base, name) => {
                let p = self.value(base, out)?;
                let schema = record(self.types, &base.ty).expect("checked record");
                let index = schema
                    .iter()
                    .position(|(n, _)| n == name)
                    .expect("checked field");
                self.builder(out).word(p, index)
            }
            Kind::Items(xs) => {
                let p = self.builder(out).sequence(xs.len());
                let buffer = self.builder(out).word(p, 1);
                for (i, x) in xs.iter().enumerate() {
                    let v = self.value(x, out)?;
                    self.builder(out).write(buffer, i + 2, v);
                }
                p
            }
            Kind::Repeat(x, n) => {
                let value = self.value(x, out)?;
                let mut b = self.builder(out);
                let p = b.sequence(*n);
                b.fill(p, value);
                p
            }
            Kind::Variant(tag, args) => {
                let positive = matches!(tag.as_str(), "Some" | "Ok");
                let flag = self.literal(i64::from(positive), out);
                let value = if let Some(payload) = args.first() {
                    self.value(payload, out)?
                } else {
                    self.literal(0, out)
                };
                self.builder(out).pack(&[flag, value])
            }
            Kind::Try(inner) => {
                let value = self.value(inner, out)?;
                let mut b = self.builder(out);
                let ok = b.word(value, 0);
                b.out
                    .push(Step::If(ok, vec![], vec![Step::Return(Some(value))]));
                b.word(value, 1)
            }
            Kind::Op(Op::Str, args) => self.formatted(&args[0], out)?,
            Kind::Op(Op::Len, args) => {
                let p = self.inspect(&args[0], out)?;
                self.builder(out)
                    .word(p, usize::from(args[0].ty == Ty::Text))
            }
            Kind::Op(Op::IsOk | Op::IsSome, args) => {
                let p = self.value(&args[0], out)?;
                self.builder(out).word(p, 0)
            }
            Kind::Op(Op::Get, args) => {
                let (flag, value) = self.lookup(args, out)?;
                self.builder(out).pack(&[flag, value])
            }
            Kind::Op(Op::UnwrapOr, args) => {
                let (flag, value) = if let Kind::Op(Op::Get, indexed) = &args[0].kind {
                    self.lookup(indexed, out)?
                } else {
                    let p = self.value(&args[0], out)?;
                    let mut b = self.builder(out);
                    (b.word(p, 0), b.word(p, 1))
                };
                // Fallback expressions can trap or print even on success.
                let fallback = self.value(&args[1], out)?;
                self.builder(out).select(flag, value, fallback)
            }
            Kind::Op(op @ (Op::ParseInt | Op::Push | Op::Set), args) => {
                let routine = match op {
                    Op::ParseInt => Routine::Parse,
                    Op::Push => Routine::Append,
                    _ => Routine::Replace,
                };
                let values = args
                    .iter()
                    .map(|v| self.value(v, out))
                    .collect::<Result<Vec<_>>>()?;
                self.builder(out).call(routine, &values)
            }
            Kind::Op(Op::Contains, args) => {
                let seq = self.inspect(&args[0], out)?;
                let v = self.value(&args[1], out)?;
                let mut b = self.builder(out);
                let bound = b.word(seq, 0);
                let index = b.lit(0);
                let found = b.lit(0);
                let one = b.lit(1);
                let test = b.slot();
                let mut body = vec![];
                let item = self.builder(&mut body).item(seq, index);
                let equal = self.equal(&args[1].ty, item, v, &mut body);
                body.push(Step::Copy(found, equal));
                body.push(Step::Calc(index, "+".into(), index, one));
                out.push(Step::Loop(
                    vec![
                        (vec![Step::Calc(test, "<".into(), index, bound)], test),
                        (vec![Step::Calc(test, "!=".into(), found, one)], test),
                    ],
                    body,
                ));
                found
            }
            _ => return Ok(None),
        }))
    }

    // Only dereference a variant payload after proving both tags agree.
    // Lists short-circuit at the first mismatch, including unequal lengths.
    pub(super) fn equal(&mut self, ty: &Ty, a: Slot, b: Slot, out: &mut Block) -> Slot {
        let mut cx = self.builder(out);
        match ty {
            Ty::Int | Ty::Bool => cx.calc(a, "==", b),
            Ty::Text => {
                let cmp = cx.call(Routine::Compare, &[a, b]);
                let zero = cx.lit(0);
                cx.calc(cmp, "==", zero)
            }
            Ty::List(item) | Ty::Array(item, _) => {
                let n = cx.word(a, 0);
                let m = cx.word(b, 0);
                let result = cx.calc(n, "==", m);
                let index = cx.lit(0);
                let one = cx.lit(1);
                let more = cx.slot();
                let mut body = vec![];
                let mut items = self.builder(&mut body);
                let x = items.item(a, index);
                let y = items.item(b, index);
                let ok = self.equal(item, x, y, &mut body);
                body.push(Step::Copy(result, ok));
                body.push(Step::Calc(index, "+".into(), index, one));
                out.push(Step::Loop(
                    vec![
                        (vec![], result),
                        (vec![Step::Calc(more, "<".into(), index, n)], more),
                    ],
                    body,
                ));
                result
            }
            Ty::Named(name, args) if name == "Option" || name == "Result" => {
                let x = cx.word(a, 0);
                let y = cx.word(b, 0);
                let same = cx.calc(x, "==", y);
                let left = cx.word(a, 1);
                let right = cx.word(b, 1);
                let mut compare = |item: &Ty| {
                    let mut body = vec![];
                    let ok = self.equal(item, left, right, &mut body);
                    body.push(Step::Copy(same, ok));
                    body
                };
                let positive = compare(&args[0]);
                let negative = args.get(1).map(compare).unwrap_or_default();
                out.push(Step::If(
                    same,
                    vec![Step::If(x, positive, negative)],
                    vec![],
                ));
                same
            }
            Ty::Named(..) => {
                let mut same = cx.lit(1);
                let fields = record(self.types, ty).expect("checked record");
                for (i, (_, field)) in fields.iter().enumerate() {
                    let mut code = self.builder(out);
                    let x = code.word(a, i);
                    let y = code.word(b, i);
                    let ok = self.equal(field, x, y, out);
                    same = self.builder(out).calc(same, "*", ok);
                }
                same
            }
            _ => unreachable!("unsupported type"),
        }
    }
}

// No handle can leave a function returning Int, Bool or Unit. Restore the
// caller's mark on every exit, including early returns through nested arms.
pub(in crate::backend) fn reclaim(program: &ir::Program, unit: &mut Unit) {
    fn restore(body: &mut Block, mark: &Step) {
        let mut result = Vec::with_capacity(body.len());
        for mut step in std::mem::take(body) {
            match &mut step {
                Step::Return(_) => result.push(mark.clone()),
                Step::If(_, a, b) => {
                    restore(a, mark);
                    restore(b, mark);
                }
                Step::Loop(tests, b) => {
                    for (test, _) in tests {
                        restore(test, mark);
                    }
                    restore(b, mark);
                }
                _ => (),
            }
            result.push(step);
        }
        *body = result;
    }
    for (f, ir) in unit.functions.iter_mut().zip(&program.functions) {
        if !matches!(ir.sig.result, Ty::Int | Ty::Bool | Ty::Unit) || !opt::calls(&f.body) {
            continue;
        }
        let arena = f.slots;
        let mark = arena + 1;
        f.slots += 2;
        let store = Step::Store(arena, mark, Width::Word);
        restore(&mut f.body, &store);
        if !matches!(f.body.last(), Some(Step::Return(_))) {
            f.body.push(store);
        }
        f.body.insert(0, Step::Load(mark, arena, Width::Word));
        f.body.insert(0, Step::Address(arena, Address::Arena));
    }
}

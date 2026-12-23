use super::*;
mod maps;
mod runtime;
mod values;
use crate::ir::{ArmBody, Effect, Expr, Kind, Op, Pattern, Stmt, Ty};
use runtime::{Builder, Routine, Runtime};
use std::collections::{HashMap, HashSet};
pub(super) use values::reclaim;

fn unsupported(at: Pos, what: impl std::fmt::Display) -> crate::Diagnostic {
    at.error(
        "E101",
        format!("direct backends do not support {what}. Use --target rust for the full runtime"),
    )
}
fn scalar(ty: &Ty) -> bool {
    matches!(ty, Ty::Int | Ty::Bool | Ty::Text)
}

pub(super) fn lower(program: &ir::Program, target: Target, backend: Backend) -> Result<Unit> {
    // Keep the compact scalar representation when the entire module fits.
    // A second pass gives all functions the same internal value ABI.
    match lower_with(program, target, backend, false) {
        Err(err) if err.code == "E101" && backend != Backend::Object => {
            lower_with(program, target, backend, true)
        }
        result => result,
    }
}

fn lower_with(
    program: &ir::Program,
    target: Target,
    backend: Backend,
    managed: bool,
) -> Result<Unit> {
    let mut unit = Unit {
        wasm: backend == Backend::Wasm,
        ..Unit::default()
    };
    let start = Pos {
        file: 0,
        line: 1,
        column: 1,
    };
    unit.stats = managed
        && (target == Target::Tests || program.functions.iter().any(|f| f.sig.name == "main"))
        && std::env::var("KRYGO_DIRECT_STATS").as_deref() == Ok("1");
    if managed {
        let mib = match std::env::var("KRYGO_DIRECT_ARENA_MIB") {
            Err(std::env::VarError::NotPresent) => 64,
            value => value
                .ok()
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|n| (1..=1024).contains(n))
                .ok_or_else(|| {
                    start.error("E102", "KRYGO_DIRECT_ARENA_MIB expects 1 through 1024")
                })?,
        };
        unit.arena_size = mib << 20;
    }
    let mut runtime = Runtime::new(
        managed,
        program.functions.len() + usize::from(target == Target::Tests),
    );
    let pool = if managed {
        vec![]
    } else {
        flat::vocabulary(program)
    };
    let supports = |ty: &Ty| scalar(ty) || managed && values::supported(&program.types, ty);
    let indices: HashMap<_, _> = program
        .functions
        .iter()
        .enumerate()
        .map(|(i, f)| (f.sig.name.as_str(), i))
        .collect();
    let mut symbols = HashSet::new();
    for f in &program.functions {
        let sig = &f.sig;
        let foreign = f.foreign.is_some();
        let name = f.foreign.as_ref().unwrap_or(&sig.name).clone();
        let main = sig.name == "main" && target != Target::Tests;
        let export = main || f.exported && target != Target::Tests;
        if foreign && backend != Backend::Object {
            return Err(f.at.error(
                "E100",
                "external C declarations require --target object or --target native with --link",
            ));
        }
        if backend == Backend::Object && (export || foreign) && !elf::c_identifier(&name) {
            return Err(f.at.error(
                "E100",
                format!("'{name}' cannot be used as a C header symbol"),
            ));
        }
        if (export || foreign) && !symbols.insert(name.clone()) {
            return Err(f
                .at
                .error("E100", format!("duplicate external symbol '{name}'")));
        }
        if ((foreign || export && matches!(backend, Backend::Wasm | Backend::Object))
            && (sig
                .params
                .iter()
                .any(|(_, t)| !matches!(t, Ty::Int | Ty::Bool))
                || !matches!(sig.result, Ty::Int | Ty::Bool | Ty::Unit)))
            || !sig.generics.is_empty()
            || sig.params.iter().any(|(_, t)| !supports(t))
            || (!supports(&sig.result) && sig.result != Ty::Unit)
        {
            return Err(unsupported(f.at, format!("signature of '{}'", sig.name)));
        }
        if backend != Backend::Wasm && sig.params.len() > 6 {
            return Err(f.at.error(
                "E101",
                "this machine-code backend currently accepts at most six parameters",
            ));
        }
        if backend == Backend::Object
            && export
            && (sig.params.iter().any(|(_, ty)| *ty == Ty::Bool) || sig.result == Ty::Bool)
        {
            return Err(f.at.error(
                "E100",
                "C exports accept Int arguments and return Int or Unit",
            ));
        }
        for &effect in &sig.effects {
            if !(effect == Effect::Console
                || effect == Effect::Foreign && backend == Backend::Object)
            {
                return Err(unsupported(f.at, effect.name()));
            }
        }
        if main {
            unit.entry = Some(unit.functions.len());
        }
        let mut cx = Lower::new(&mut unit, &indices, &pool, &program.types, &mut runtime);
        let mut body = vec![];
        for (param, ty) in &sig.params {
            let slot = cx.alloc();
            cx.vars.push((param.clone(), Binding::Value(slot)));
            // External Wasm callers can supply any i64 for a Bool.
            if *ty == Ty::Bool && export && backend == Backend::Wasm {
                body.push(Step::Calc(slot, "normalize".into(), slot, slot));
            }
        }
        cx.block(&f.body, &mut body)?;
        let slots = cx.slots;
        unit.functions.push(Func {
            name,
            export,
            foreign,
            params: sig.params.len(),
            result: sig.result != Ty::Unit,
            slots,
            body,
        });
    }
    if target == Target::Tests {
        unit.entry = Some(unit.functions.len());
        let mut cx = Lower::new(&mut unit, &indices, &pool, &program.types, &mut runtime);
        let mut body = vec![];
        for (name, test) in &program.tests {
            cx.text(&format!("test {name}\n"), &mut body);
            cx.block(test, &mut body)?;
        }
        cx.text(&format!("{} passed\n", program.tests.len()), &mut body);
        let slots = cx.slots;
        unit.functions.push(Func {
            name: "main".into(),
            export: true,
            slots,
            body,
            ..Func::default()
        });
    }
    if !unit.functions.iter().any(|f| f.export && !f.foreign) {
        return Err(start.error(
            "E101",
            "expected fn main or at least one public function to export",
        ));
    }
    if matches!(backend, Backend::Native | Backend::Pe | Backend::MachO) && unit.entry.is_none() {
        return Err(start.error("E024", "missing entry point fn main()"));
    }
    runtime.emit(&mut unit);
    if unit.arena && unit.stats {
        runtime::statistics(&mut unit);
    }
    if backend == Backend::Wasm
        && unit.console
        && unit
            .functions
            .iter()
            .any(|f| f.export && f.name == "memory")
    {
        return Err(start.error("E101", "the WebAssembly console reserves the memory export"));
    }
    Ok(unit)
}

enum Binding {
    Value(Slot),
    Fields(Vec<(String, Slot)>),
}
struct Lower<'a> {
    unit: &'a mut Unit,
    indices: &'a HashMap<&'a str, usize>,
    pool: &'a [String],
    types: &'a [ir::Data],
    runtime: &'a mut Runtime,
    vars: Vec<(String, Binding)>,
    slots: usize,
    published: Vec<(Slot, bool)>,
}
impl<'a> Lower<'a> {
    fn new(
        unit: &'a mut Unit,
        indices: &'a HashMap<&'a str, usize>,
        pool: &'a [String],
        types: &'a [ir::Data],
        runtime: &'a mut Runtime,
    ) -> Self {
        Self {
            unit,
            indices,
            pool,
            types,
            runtime,
            vars: vec![],
            slots: 0,
            published: vec![],
        }
    }
    fn builder<'b>(&'b mut self, out: &'b mut Block) -> Builder<'b> {
        Builder {
            unit: self.unit,
            runtime: self.runtime,
            slots: &mut self.slots,
            out,
        }
    }
    fn alloc(&mut self) -> Slot {
        let slot = self.slots;
        self.slots += 1;
        slot
    }
    fn literal(&mut self, n: i64, out: &mut Block) -> Slot {
        let slot = self.alloc();
        out.push(Step::Const(slot, n));
        slot
    }
    fn get(&self, name: &str) -> &Binding {
        &self
            .vars
            .iter()
            .rev()
            .find(|(n, _)| n == name)
            .expect("checked binding")
            .1
    }
    fn var(&self, name: &str, at: Pos) -> Result<Slot> {
        match self.get(name) {
            Binding::Value(n) => Ok(*n),
            _ => Err(unsupported(at, "a string value here")),
        }
    }
    fn text(&mut self, s: &str, out: &mut Block) {
        if s.is_empty() {
            return;
        }
        self.unit.console = true;
        let offset = self.unit.text.len();
        self.unit.text.extend_from_slice(s.as_bytes());
        out.push(Step::Text(offset, s.len()));
    }
    fn fields(&mut self, e: &Expr, out: &mut Block) -> Result<Vec<(String, Slot)>> {
        let mut items = vec![];
        match &e.kind {
            Kind::Var(n) => {
                if let Binding::Fields(parts) = self.get(n) {
                    return Ok(parts.clone());
                } else {
                    return Err(unsupported(e.at, "aggregate source"));
                }
            }
            Kind::Record(fields) if fields.len() <= 128 => {
                for (name, x) in fields {
                    items.push((name.clone(), self.value(x, out)?))
                }
                items.sort_unstable_by(|a, b| a.0.cmp(&b.0));
            }
            Kind::Items(xs) if xs.len() <= 128 && matches!(e.ty, Ty::Array(..)) => {
                for x in xs {
                    items.push((String::new(), self.value(x, out)?))
                }
            }
            Kind::Repeat(x, n) if *n <= 128 && matches!(e.ty, Ty::Array(..)) => {
                let v = self.value(x, out)?;
                items.resize(*n, (String::new(), v));
            }
            _ => {
                return Err(unsupported(
                    e.at,
                    "this aggregate (use a flat record or a small fixed array)",
                ))
            }
        }
        Ok(items)
    }
    // Freeze all fields before assignment, including aliases and swaps.
    fn snapshot(&mut self, e: &Expr, out: &mut Block) -> Result<Vec<(String, Slot)>> {
        let mut fields = self.fields(e, out)?;
        for (_, slot) in &mut fields {
            let d = self.alloc();
            out.push(Step::Copy(d, *slot));
            *slot = d;
        }
        Ok(fields)
    }
    fn equals_index(&mut self, i: usize, key: Slot, out: &mut Block) -> Slot {
        let index = self.literal(i as i64, out);
        let guard = self.alloc();
        out.push(Step::Calc(guard, "==".into(), key, index));
        guard
    }
    fn select(
        &mut self,
        values: &[(String, Slot)],
        key: Slot,
        base: Slot,
        out: &mut Block,
    ) -> Slot {
        let mut current = base;
        for (i, (_, value)) in values.iter().enumerate() {
            let test = self.equals_index(i, key, out);
            let next = self.alloc();
            out.push(Step::Select(next, test, *value, current));
            current = next;
        }
        current
    }
    fn print(&mut self, e: &Expr, out: &mut Block) -> Result<()> {
        match &e.kind {
            Kind::Text(s) => self.text(s, out),
            Kind::Join(parts) => {
                for part in parts {
                    self.print(part, out)?
                }
            }
            Kind::Op(Op::Str, args) => self.print(&args[0], out)?,
            _ if e.ty == Ty::Text && self.runtime.enabled => {
                let text = self.value(e, out)?;
                let mut b = self.builder(out);
                let ptr = b.text_data(text);
                let len = b.word(text, 0);
                b.out.push(Step::Span(ptr, len));
            }
            _ if e.ty == Ty::Text => {
                let key = self.value(e, out)?;
                if self.pool.len() > 256 {
                    return Err(unsupported(e.at, "more than 256 dynamic text alternatives"));
                }
                for (i, s) in self.pool.iter().enumerate() {
                    let guard = self.equals_index(i, key, out);
                    let mut body = vec![];
                    self.text(s, &mut body);
                    out.push(Step::If(guard, body, vec![]));
                }
            }
            _ if e.ty == Ty::Int => {
                let slot = self.value(e, out)?;
                self.unit.numbers = true;
                out.push(Step::Number(slot));
            }
            _ if e.ty == Ty::Bool => {
                let slot = self.value(e, out)?;
                let (mut yes, mut no) = (vec![], vec![]);
                self.text("true", &mut yes);
                self.text("false", &mut no);
                out.push(Step::If(slot, yes, no));
            }
            _ => return Err(unsupported(e.at, "this print operand")),
        }
        Ok(())
    }
    // Factor a chain of constant updates into one checked addition.
    // Only speculate comparisons of slots and integer literals. A call,
    // division or even checked addition in an else-if must stay conditional.
    fn update(
        &mut self,
        test: Slot,
        yes: &ir::Block,
        no: &ir::Block,
        out: &mut Block,
        remaining: u8,
    ) -> Result<Option<(Slot, Slot)>> {
        // Bound speculative work and the cost of a failed match.
        if remaining == 0 {
            return Ok(None);
        }
        let Some((name, amount)) = ir::adjustment(yes) else {
            return Ok(None);
        };
        let Binding::Value(dest) = self.get(name) else {
            return Ok(None);
        };
        let dest = *dest;
        let other = if no.is_empty() {
            if amount == 1 {
                return Ok(Some((dest, test)));
            }
            self.literal(0, out)
        } else if let Some((other, value)) = ir::adjustment(no) {
            if other != name {
                return Ok(None);
            }
            self.literal(value, out)
        } else if let [Stmt::If(cond, a, b)] = no.as_slice() {
            let Kind::Binary(l, op, r) = &cond.kind else {
                return Ok(None);
            };
            let simple =
                |e: &Expr| matches!(e.kind, Kind::Var(_) | Kind::Int(_)) && e.ty == Ty::Int;
            if !simple(l)
                || !simple(r)
                || !matches!(op.as_str(), "<" | "<=" | ">" | ">=" | "==" | "!=")
            {
                return Ok(None);
            }
            let (start, slots) = (out.len(), self.slots);
            let next = self.value(cond, out)?;
            match self.update(next, a, b, out, remaining - 1)? {
                Some((d, x)) if d == dest => x,
                _ => {
                    out.truncate(start);
                    self.slots = slots;
                    return Ok(None);
                }
            }
        } else {
            return Ok(None);
        };
        let value = self.literal(amount, out);
        let offset = self.alloc();
        out.push(Step::Select(offset, test, value, other));
        Ok(Some((dest, offset)))
    }
    fn loop_tests(&mut self, e: &Expr, tests: &mut Vec<(Block, Slot)>) -> Result<()> {
        if let Kind::Binary(l, op, r) = &e.kind {
            if op == "&&" {
                self.loop_tests(l, tests)?;
                return self.loop_tests(r, tests);
            }
        }
        let mut check = vec![];
        let test = self.value(e, &mut check)?;
        tests.push((check, test));
        Ok(())
    }
    // A loop with no reference assignment to an enclosing binding only
    // needs its temporary storage for one iteration. The final test may
    // allocate too. Its mark is restored once more on normal loop exit.
    fn repeat(
        &mut self,
        scope: (usize, usize),
        tests: Vec<(Block, Slot)>,
        mut body: Block,
        out: &mut Block,
    ) {
        let (first, prior) = scope;
        if !self.runtime.enabled
            || !(opt::calls(&body) || tests.iter().any(|(test, _)| opt::calls(test)))
        {
            out.push(Step::Loop(tests, body));
            return;
        }
        let mut texts = true;
        let mut escaping = HashSet::new();
        for &(slot, text) in &self.published[prior..] {
            if slot < first {
                escaping.insert(slot);
                texts &= text;
            }
        }
        let local = escaping.is_empty();
        let carried = !local && !values::overwrite(&body, &mut escaping.clone());
        if carried && !texts {
            out.push(Step::Loop(tests, body));
            return;
        }
        self.unit.arena = true;
        let arena = self.alloc();
        let mark = self.alloc();
        out.push(Step::Address(arena, Address::Arena));
        out.push(Step::Load(mark, arena, Width::Word));
        let rewind = Step::Store(arena, mark, Width::Word);
        if carried {
            let mut roots: Vec<_> = escaping.into_iter().collect();
            roots.sort_unstable();
            let threshold = self.builder(out).offset(mark, 32768);
            self.builder(&mut body)
                .compact_text(arena, mark, threshold, &roots);
            out.push(Step::Loop(tests, body));
        } else if local {
            body.push(rewind.clone());
            out.push(Step::Loop(tests, body));
            out.push(rewind);
        } else {
            // The test can inspect the previous iteration. Only rewind on
            // entry to a body that must replace every escaping handle. The
            // final iteration stays live for users after the loop.
            body.insert(0, rewind);
            out.push(Step::Loop(tests, body));
        }
    }
    fn block(&mut self, stmts: &ir::Block, out: &mut Block) -> Result<()> {
        let before = self.vars.len();
        for stmt in stmts {
            let scope = (self.slots, self.published.len());
            match stmt {
                Stmt::Let(n, _, e)
                    if !self.runtime.enabled && matches!(e.ty, Ty::Array(..) | Ty::Named(..)) =>
                {
                    let parts = self.snapshot(e, out)?;
                    self.vars.push((n.clone(), Binding::Fields(parts)));
                }
                Stmt::Set(n, e)
                    if !self.runtime.enabled && matches!(e.ty, Ty::Array(..) | Ty::Named(..)) =>
                {
                    let parts = self.snapshot(e, out)?;
                    let Binding::Fields(dest) = self.get(n) else {
                        return Err(unsupported(e.at, "aggregate assignment"));
                    };
                    for ((_, d), (_, v)) in dest.iter().zip(parts) {
                        out.push(Step::Copy(*d, v))
                    }
                }
                Stmt::Let(n, _, e) => {
                    // A fresh expression result already owns a slot. A
                    // reference to another variable still needs a snapshot.
                    let first_temp = self.slots;
                    let mut value = self.value(e, out)?;
                    if value < first_temp {
                        let copy = self.alloc();
                        out.push(Step::Copy(copy, value));
                        value = copy;
                    }
                    self.vars.push((n.clone(), Binding::Value(value)));
                }
                Stmt::Set(n, e) => {
                    let dest = self.var(n, e.at)?;
                    if self.runtime.enabled && !matches!(e.ty, Ty::Int | Ty::Bool | Ty::Float) {
                        self.published.push((dest, e.ty == Ty::Text));
                        if self.update_sequence(n, dest, e, out)?
                            || self.update_map(n, dest, e, out)?
                        {
                            continue;
                        }
                    }
                    let first_temp = self.slots;
                    let value = self.value(e, out)?;
                    // A straight-line expression may write its final result
                    // directly into the destination after reading all operands.
                    match out.last_mut() {
                        Some(
                            Step::Calc(slot, ..)
                            | Step::Call(Some(slot), ..)
                            | Step::Const(slot, _),
                        ) if value >= first_temp && *slot == value => *slot = dest,
                        _ if dest != value => out.push(Step::Copy(dest, value)),
                        _ => {}
                    }
                }
                Stmt::Eval(e) => self.action(e, out)?,
                Stmt::Return(e) => {
                    let result = if e.ty == Ty::Unit {
                        self.action(e, out)?;
                        None
                    } else {
                        Some(self.value(e, out)?)
                    };
                    out.push(Step::Return(result));
                }
                Stmt::If(cond, yes, no) => {
                    let test = self.value(cond, out)?;
                    if let Some((dest, delta)) = self.update(test, yes, no, out, 4)? {
                        out.push(Step::Calc(dest, "+".into(), dest, delta));
                        continue;
                    }
                    let (mut a, mut b) = (vec![], vec![]);
                    self.block(yes, &mut a)?;
                    self.block(no, &mut b)?;
                    out.push(Step::If(test, a, b));
                }
                Stmt::While(cond, body) => {
                    let (mut tests, mut repeat) = (vec![], vec![]);
                    self.loop_tests(cond, &mut tests)?;
                    self.block(body, &mut repeat)?;
                    self.repeat(scope, tests, repeat, out);
                }
                Stmt::For(n, start, Some(end), body) => {
                    let first = self.value(start, out)?;
                    let last = self.value(end, out)?;
                    let (index, bound, test) = (self.alloc(), self.alloc(), self.alloc());
                    out.push(Step::Copy(index, first));
                    out.push(Step::Copy(bound, last));
                    let one = self.literal(1, out);
                    let mut repeat = vec![];
                    self.vars.push((n.clone(), Binding::Value(index)));
                    self.block(body, &mut repeat)?;
                    self.vars.pop();
                    repeat.push(Step::Calc(index, "+".into(), index, one));
                    self.repeat(
                        scope,
                        vec![(vec![Step::Calc(test, "<".into(), index, bound)], test)],
                        repeat,
                        out,
                    );
                }
                Stmt::For(name, e, None, body)
                    if self.runtime.enabled
                        && (e.ty.item().is_some() || matches!(e.ty, Ty::Map(..))) =>
                {
                    let value = self.value(e, out)?;
                    let seq = self.alloc();
                    out.push(Step::Copy(seq, value));
                    let mut b = self.builder(out);
                    let index = b.lit(0);
                    let bound = b.word(seq, 0);
                    let one = b.lit(1);
                    let test = b.slot();
                    let mut repeat = vec![];
                    let item = if matches!(e.ty, Ty::Map(..)) {
                        self.builder(&mut repeat).map_item(seq, index, false)
                    } else {
                        self.builder(&mut repeat).item(seq, index)
                    };
                    self.vars.push((name.clone(), Binding::Value(item)));
                    self.block(body, &mut repeat)?;
                    self.vars.pop();
                    repeat.push(Step::Calc(index, "+".into(), index, one));
                    self.repeat(
                        scope,
                        vec![(vec![Step::Calc(test, "<".into(), index, bound)], test)],
                        repeat,
                        out,
                    );
                }
                Stmt::For(name, e, None, body) if matches!(e.ty, Ty::Array(..)) => {
                    let values = self.snapshot(e, out)?;
                    let index = self.literal(0, out);
                    let bound = self.literal(values.len() as i64, out);
                    let one = self.literal(1, out);
                    let test = self.alloc();
                    let mut repeat = vec![];
                    let item = self.select(&values, index, bound, &mut repeat);
                    self.vars.push((name.clone(), Binding::Value(item)));
                    self.block(body, &mut repeat)?;
                    self.vars.pop();
                    repeat.push(Step::Calc(index, "+".into(), index, one));
                    self.repeat(
                        scope,
                        vec![(vec![Step::Calc(test, "<".into(), index, bound)], test)],
                        repeat,
                        out,
                    );
                }
                Stmt::For(_, e, None, _) => return Err(unsupported(e.at, "collection iteration")),
            }
        }
        self.vars.truncate(before);
        Ok(())
    }
    fn call(
        &mut self,
        dst: Option<Slot>,
        name: &str,
        args: &[Expr],
        result: &Ty,
        out: &mut Block,
    ) -> Result<()> {
        // Direct functions have immutable parameters. A scalar result
        // cannot carry a reference to one back into the calling scope.
        let borrow =
            self.runtime.enabled && matches!(result, Ty::Int | Ty::Float | Ty::Bool | Ty::Unit);
        let values = args
            .iter()
            .map(|v| {
                if borrow {
                    self.inspect(v, out)
                } else {
                    self.value(v, out)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        out.push(Step::Call(dst, self.indices[name], values));
        Ok(())
    }
    fn action(&mut self, e: &Expr, out: &mut Block) -> Result<()> {
        match &e.kind {
            Kind::Call(n, _, args) => self.call(None, n, args, &e.ty, out)?,
            Kind::Op(Op::Print, args) => {
                self.print(&args[0], out)?;
                self.text("\n", out);
            }
            Kind::Op(Op::Assert, args) => {
                let slot = self.value(&args[0], out)?;
                out.push(Step::Check(slot));
            }
            Kind::Op(Op::AssertEq, args) => {
                let a = self.value(&args[0], out)?;
                let b = self.value(&args[1], out)?;
                let test = if self.runtime.enabled {
                    self.equal(&args[0].ty, a, b, out)
                } else {
                    self.builder(out).calc(a, "==", b)
                };
                out.push(Step::Check(test));
            }
            Kind::Match(subject, arms) => self.branch(subject, arms, None, out)?,
            _ => return Err(unsupported(e.at, "this effect or statement")),
        }
        Ok(())
    }
    fn branch(
        &mut self,
        subject: &Expr,
        arms: &[ir::Arm],
        dst: Option<Slot>,
        out: &mut Block,
    ) -> Result<()> {
        if subject.ty != Ty::Bool && !self.runtime.enabled {
            return Err(unsupported(subject.at, "this match subject"));
        }
        let subject_slot = self.value(subject, out)?;
        let tag = if subject.ty == Ty::Bool {
            subject_slot
        } else {
            self.builder(out).word(subject_slot, 0)
        };
        // Every variant is checked by the front-end. Evaluate the subject
        // once, test each tag and only then touch its payload words.
        let mut cases = Vec::with_capacity(arms.len());
        for arm in arms {
            let mut body = vec![];
            let saved = self.vars.len();
            let expected = match &arm.pattern {
                Pattern::Wildcard => None,
                Pattern::Bool(v) => Some(i64::from(*v)),
                Pattern::Variant(name, bindings) => {
                    for (i, binding) in bindings.iter().enumerate() {
                        if binding != "_" {
                            let item = self.builder(&mut body).word(subject_slot, i + 1);
                            self.vars.push((binding.clone(), Binding::Value(item)));
                        }
                    }
                    Some(values::tag(self.types, &subject.ty, name))
                }
            };
            match &arm.body {
                ArmBody::Block(b, _) => self.block(b, &mut body)?,
                ArmBody::Value(v) => {
                    if let Some(slot) = dst {
                        let rhs = self.value(v, &mut body)?;
                        body.push(Step::Copy(slot, rhs));
                    } else {
                        self.action(v, &mut body)?
                    }
                }
            }
            self.vars.truncate(saved);
            cases.push((expected, body));
        }
        let (_, mut rest) = cases.pop().expect("exhaustive match");
        for (expected, body) in cases.into_iter().rev() {
            let value = expected.expect("wildcard must be last");
            if value == 0 {
                rest = vec![Step::If(tag, rest, body)];
            } else {
                let mut check = vec![];
                let cond = self.equals_index(value as usize, tag, &mut check);
                check.push(Step::If(cond, body, rest));
                rest = check;
            }
        }
        out.extend(rest);
        Ok(())
    }
    fn value(&mut self, e: &Expr, out: &mut Block) -> Result<Slot> {
        if self.runtime.enabled {
            if !values::supported(self.types, &e.ty) {
                return Err(unsupported(e.at, &e.ty));
            }
            if let Some(slot) = self.managed(e, out)? {
                return Ok(slot);
            }
        } else if !scalar(&e.ty) {
            return Err(unsupported(e.at, &e.ty));
        }
        match &e.kind {
            Kind::Var(n) => return self.var(n, e.at),
            Kind::Field(host, name) => {
                return self
                    .fields(host, out)?
                    .into_iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, v)| v)
                    .ok_or_else(|| unsupported(e.at, "field"));
            }
            Kind::Op(Op::Len, args) if matches!(args[0].ty, Ty::Array(..)) => {
                let fields = self.fields(&args[0], out)?;
                return Ok(self.literal(fields.len() as i64, out));
            }
            Kind::Op(Op::Len, args) if args[0].ty == Ty::Text => {
                let key = self.value(&args[0], out)?;
                if self.pool.len() > 256 {
                    return Err(unsupported(e.at, "more than 256 dynamic text alternatives"));
                }
                let mut values = vec![];
                for text in self.pool {
                    values.push((
                        String::new(),
                        self.literal(text.chars().count() as i64, out),
                    ))
                }
                let zero = self.literal(0, out);
                return Ok(self.select(&values, key, zero, out));
            }
            Kind::Op(Op::UnwrapOr, args) => {
                if let Kind::Op(Op::Get, indexed) = &args[0].kind {
                    if matches!(indexed[0].ty, Ty::Array(..)) {
                        let values = self.fields(&indexed[0], out)?;
                        let key = self.value(&indexed[1], out)?;
                        let fallback = self.value(&args[1], out)?;
                        return Ok(self.select(&values, key, fallback, out));
                    }
                }
                return Err(unsupported(e.at, "non-array fallback"));
            }
            Kind::Text(_) | Kind::Binary(..) if e.ty == Ty::Text => {
                let text = flat::constant(e)
                    .ok_or_else(|| unsupported(e.at, "dynamic text concatenation"))?;
                let id = self
                    .pool
                    .binary_search(&text)
                    .map_err(|_| unsupported(e.at, "text value"))?;
                return Ok(self.literal(id as i64, out));
            }
            Kind::Int(n) => return Ok(self.literal(*n, out)),
            Kind::Bool(v) => return Ok(self.literal(i64::from(*v), out)),
            _ => {}
        }
        let dst = self.alloc();
        match &e.kind {
            Kind::Unary(op, v) => {
                let src = self.value(v, out)?;
                let zero = self.literal(0, out);
                out.push(Step::Calc(
                    dst,
                    if op == "!" { "==" } else { "-" }.into(),
                    zero,
                    src,
                ));
            }
            Kind::Binary(l, op, r) if op == "&&" || op == "||" => {
                let left = self.value(l, out)?;
                let mut right = vec![];
                let rhs = self.value(r, &mut right)?;
                right.push(Step::Copy(dst, rhs));
                let skip = vec![Step::Copy(dst, left)];
                out.push(if op == "&&" {
                    Step::If(left, right, skip)
                } else {
                    Step::If(left, skip, right)
                });
            }
            Kind::Binary(l, op, r) => {
                let left = self.value(l, out)?;
                let right = self.value(r, out)?;
                out.push(Step::Calc(dst, op.clone(), left, right));
            }
            Kind::Call(name, _, args) => self.call(Some(dst), name, args, &e.ty, out)?,
            Kind::Match(subject, arms) => self.branch(subject, arms, Some(dst), out)?,
            _ => return Err(unsupported(e.at, "this expression")),
        }
        Ok(dst)
    }
}

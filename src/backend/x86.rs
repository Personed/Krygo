//! System V x86-64. Keep hot slots in callee-saved registers for the whole
//! function. Their original frame slots store the incoming register values.
//! Other slots stay in memory. All call sites remain 16-byte aligned.
use super::*;
mod windows;

const ARGS: [u8; 6] = [7, 6, 2, 1, 8, 9]; // rdi, rsi, rdx, rcx, r8, r9

#[derive(Default)]
struct Code {
    b: Vec<u8>,
    refs: Vec<(usize, u32)>,
    in_rax: Option<Slot>,
    plan: native::Plan,
    flags: Option<u8>,
    registers: Vec<Option<u8>>,
    saved: Vec<(Slot, u8)>,
}
impl Code {
    fn emit(&mut self, bytes: &[u8]) {
        self.in_rax = None;
        self.b.extend_from_slice(bytes)
    }
    fn word(&mut self, n: i32) {
        self.emit(&n.to_le_bytes());
    }
    fn forward(&mut self, op: &[u8]) -> usize {
        self.emit(op);
        let place = self.b.len();
        self.word(0);
        place
    }
    fn reference(&mut self, op: &[u8], id: u32) {
        let offset = self.forward(op);
        self.refs.push((offset, id));
    }
    fn patch(&mut self, at: usize, target: usize) {
        self.in_rax = None;
        let displacement = (target as i64 - at as i64 - 4) as i32;
        self.b[at..at + 4].copy_from_slice(&displacement.to_le_bytes());
    }
    fn here(&mut self, at: usize) {
        self.patch(at, self.b.len());
    }
    fn allocate(&mut self, f: &Func, leaf: bool) {
        // R10 and R11 never overlap argument setup. In a leaf function
        // unused argument registers are available as well.
        let mut volatile = vec![10, 11];
        if leaf {
            volatile.extend(
                [7, 6, 8, 9]
                    .into_iter()
                    .filter(|reg| !ARGS[..f.params].contains(reg)),
            );
        }
        (self.registers, self.saved) = self.plan.assign(f, &volatile, &[3, 12, 13, 14, 15]);
        for i in 0..self.saved.len() {
            let (slot, reg) = self.saved[i];
            self.frame(reg, slot, 0x89);
        }
    }
    fn mem(&mut self, reg: u8, slot: Slot, op: u8) {
        if let Some(physical) = self.registers[slot] {
            let rex = 0x48 | ((reg >> 3) << 2) | (physical >> 3);
            let operands = 0xc0 | ((reg & 7) << 3) | (physical & 7);
            self.emit(&[rex, op, operands]);
        } else {
            self.frame(reg, slot, op);
        }
    }
    fn frame(&mut self, reg: u8, slot: Slot, op: u8) {
        let rex = if reg < 8 { 0x48 } else { 0x4c };
        let field = (reg & 7) << 3;
        let offset = -8 * (slot as i32 + 1);
        if let Ok(short) = i8::try_from(offset) {
            self.emit(&[rex, op, 0x45 | field, short as u8]);
        } else {
            self.emit(&[rex, op, 0x85 | field]);
            self.word(offset);
        }
    }
    fn constant(&mut self, reg: u8, n: i64) {
        if let Ok(imm) = u32::try_from(n) {
            if reg >= 8 {
                self.emit(&[0x41])
            }
            self.emit(&[0xb8 | (reg & 7)]);
            self.emit(&imm.to_le_bytes());
        } else {
            self.emit(&[0x48 | (reg >> 3), 0xb8 | (reg & 7)]);
            self.emit(&n.to_le_bytes());
        }
    }
    fn load(&mut self, reg: u8, slot: Slot) {
        if let Some(n) = self.plan.literal(slot) {
            self.constant(reg, n);
        } else if self.registers[slot] != Some(reg) && (reg != 0 || self.in_rax != Some(slot)) {
            self.mem(reg, slot, 0x8b);
        }
    }
    fn save(&mut self, slot: Slot) {
        if self.registers[slot] != Some(0) {
            self.mem(0, slot, 0x89);
        }
        self.in_rax = Some(slot);
    }
    fn cc(op: &str) -> u8 {
        match op {
            "==" => 4,
            "!=" => 5,
            "<" => 12,
            ">=" => 13,
            "<=" => 14,
            ">" => 15,
            _ => unreachable!(),
        }
    }
    fn condition(&mut self, s: Slot) -> u8 {
        if let Some(cc) = self.flags.take() {
            return cc;
        }
        self.load(0, s);
        self.emit(&[0x48, 0x85, 0xc0]);
        5 // ne
    }
    fn unless(&mut self, s: Slot) -> usize {
        let cc = self.condition(s);
        self.forward(&[0x0f, 0x80 | (cc ^ 1)])
    }
    fn immediate(&mut self, reg: u8, field: u8, value: i32) {
        let rex = 0x48 | (reg >> 3);
        let operands = 0xc0 | (field << 3) | (reg & 7);
        if let Ok(n) = i8::try_from(value) {
            self.emit(&[rex, 0x83, operands, n as u8]);
        } else {
            self.emit(&[rex, 0x81, operands]);
            self.word(value);
        }
    }
    fn ret(&mut self, slot: Option<Slot>) {
        if let Some(s) = slot {
            self.load(0, s);
        } else {
            self.emit(&[0x31, 0xc0]);
        }
        for i in 0..self.saved.len() {
            let (slot, reg) = self.saved[i];
            self.frame(reg, slot, 0x8b);
        }
        self.emit(&[0xc9, 0xc3]); // leave, ret
    }
    // Store f64 bit patterns in ordinary slots. No floating-point value
    // needs to survive a call in a volatile SSE register.
    fn float(&mut self, op: &str, rhs: Slot) {
        if op == "fneg" {
            self.emit(&[0x48, 0x0f, 0xba, 0xf8, 63]); // btc rax,63
            return;
        }
        self.load(1, rhs);
        self.emit(&[0x66, 0x48, 0x0f, 0x6e, 0xc0, 0x66, 0x48, 0x0f, 0x6e, 0xc9]);
        let arithmetic = match op {
            "f+" => 0x58,
            "f-" => 0x5c,
            "f*" => 0x59,
            "f/" => 0x5e,
            _ => {
                // Reverse operands for < and <= so unordered is false.
                let order = if matches!(op, "f<" | "f<=") {
                    0xc8
                } else {
                    0xc1
                };
                self.emit(&[0x66, 0x0f, 0x2e, order]); // ucomisd
                let cond = match op {
                    "f>" | "f<" => 7,
                    "f>=" | "f<=" => 3,
                    "f==" => 4,
                    "f!=" => 5,
                    _ => unreachable!(),
                };
                self.emit(&[0x0f, 0x90 | cond, 0xc0]);
                match op {
                    "f==" => self.emit(&[0x0f, 0x9b, 0xc1, 0x20, 0xc8]), // ordered && equal
                    "f!=" => self.emit(&[0x0f, 0x9a, 0xc1, 0x08, 0xc8]), // unordered || different
                    _ => {}
                }
                self.emit(&[0x0f, 0xb6, 0xc0]);
                return;
            }
        };
        self.emit(&[0xf2, 0x0f, arithmetic, 0xc1, 0x66, 0x48, 0x0f, 0x7e, 0xc0]);
    }
    fn calc(&mut self, d: Slot, op: &str, l: Slot, r: Slot) {
        let (l, r) = self.plan.operands(l, r);
        let imm = self.plan.literal(r).and_then(|n| i32::try_from(n).ok());
        if let (Some(reg), Some(n)) = (self.registers[l], imm) {
            if d == l && matches!(op, "+" | "-") {
                self.immediate(reg, if op == "+" { 0 } else { 5 }, n);
                self.reference(&[0x0f, 0x80], ARITH);
                return;
            }
        }
        self.load(0, l);
        match op {
            s if s.starts_with('f') => self.float(s, r),
            "+" | "-" => {
                if let Some(n) = imm {
                    self.immediate(0, if op == "+" { 0 } else { 5 }, n);
                } else if self.plan.literal(r).is_none() {
                    self.mem(0, r, if op == "+" { 0x03 } else { 0x2b });
                } else {
                    self.load(1, r);
                    self.emit(&[0x48, if op == "+" { 0x01 } else { 0x29 }, 0xc8]);
                }
                self.reference(&[0x0f, 0x80], ARITH);
            }
            "*" => {
                if let Some(n) = imm {
                    self.emit(&[0x48, 0x69, 0xc0]);
                    self.word(n);
                } else {
                    self.load(1, r);
                    self.emit(&[0x48, 0x0f, 0xaf, 0xc1]);
                }
                self.reference(&[0x0f, 0x80], ARITH);
            }
            "/" | "%" => {
                self.load(1, r);
                if !self.plan.safe_divisor(r) {
                    self.emit(&[0x48, 0x85, 0xc9]); // test rcx,rcx
                    self.reference(&[0x0f, 0x84], ARITH);
                    self.immediate(1, 7, -1);
                    let safe = self.forward(&[0x0f, 0x85]);
                    self.constant(2, i64::MIN);
                    self.emit(&[0x48, 0x39, 0xd0]); // cmp rax,rdx
                    self.reference(&[0x0f, 0x84], ARITH);
                    self.here(safe);
                }
                if self.plan.literal(r).is_none() {
                    // A zero high half in both operands proves unsigned
                    // division gives the signed result. SHR also clears EDX
                    // on the fast path. Keep the traps above both paths.
                    self.emit(&[0x48, 0x89, 0xc2, 0x48, 0x09, 0xca]); // mov rdx,rax; or rdx,rcx
                    self.emit(&[0x48, 0xc1, 0xea, 32, 0x75, 4]); // shr rdx,32; jnz wide
                    self.emit(&[0xf7, 0xf1, 0xeb, 5]); // div ecx; jmp done
                }
                self.emit(&[0x48, 0x99, 0x48, 0xf7, 0xf9]); // cqo, idiv rcx
                if op == "%" {
                    self.emit(&[0x48, 0x89, 0xd0]);
                }
            }
            _ => {
                let cc = Self::cc(op);
                if let Some(n) = imm {
                    self.immediate(0, 7, n);
                } else if self.plan.literal(r).is_none() {
                    self.mem(0, r, 0x3b);
                } else {
                    self.load(1, r);
                    self.emit(&[0x48, 0x39, 0xc8]);
                }
                if self.plan.flags(d) {
                    self.flags = Some(cc);
                    return;
                }
                self.emit(&[0x0f, 0x90 | cc, 0xc0, 0x0f, 0xb6, 0xc0]);
            }
        }
        self.save(d);
    }
    fn block(&mut self, body: &[Step]) {
        // Only forward the result of a store in a straight-line block.
        // Back edges and control-flow joins can enter with a different RAX.
        self.in_rax = None;
        for op in body {
            match op {
                Step::Const(d, n) => {
                    if self.plan.literal(*d).is_none() {
                        self.constant(0, *n);
                        self.save(*d);
                    }
                }
                Step::Select(d, test, yes, no) => {
                    let cc = self.condition(*test);
                    self.load(1, *yes);
                    self.load(0, *no);
                    self.emit(&[0x48, 0x0f, 0x40 | cc, 0xc1]); // cmovcc rax,rcx
                    self.save(*d);
                }
                Step::Copy(d, s) => {
                    self.load(0, *s);
                    self.save(*d);
                }
                Step::Calc(d, op, l, r) => {
                    self.calc(*d, op, *l, *r);
                }
                Step::Call(d, id, args) => {
                    for (&slot, reg) in args.iter().zip(ARGS) {
                        self.load(reg, slot);
                    }
                    self.reference(&[0xe8], *id as u32);
                    if let Some(slot) = d {
                        self.save(*slot);
                    }
                }
                Step::Return(v) => self.ret(*v),
                Step::Address(d, address) => {
                    let target = if matches!(address, Address::Arena) {
                        ARENA
                    } else {
                        DATA
                    };
                    self.reference(&[0x48, 0x8d, 0x05], target); // lea rax,[rip+rel32]
                    if let Address::Literal(offset) = address {
                        self.immediate(0, 0, *offset as i32);
                    }
                    self.save(*d);
                }
                Step::Load(d, ptr, width) => {
                    self.load(0, *ptr);
                    self.emit(match width {
                        Width::Byte => &[0x0f, 0xb6, 0x00], // movzx eax,byte [rax]
                        Width::Word => &[0x48, 0x8b, 0x00],
                    });
                    self.save(*d);
                }
                Step::Store(ptr, value, width) => {
                    self.load(0, *ptr);
                    self.load(1, *value);
                    self.emit(match width {
                        Width::Byte => &[0x88, 0x08], // mov [rax],cl
                        Width::Word => &[0x48, 0x89, 0x08],
                    });
                }
                Step::Span(ptr, len) => {
                    self.load(6, *ptr);
                    self.load(2, *len);
                    self.emit(&[0x48, 0x85, 0xd2, 0x74, 5]); // empty writes are a no-op
                    self.reference(&[0xe8], WRITE);
                }
                Step::Check(s) | Step::Capacity(s) => {
                    let cc = self.condition(*s);
                    self.reference(
                        &[0x0f, 0x80 | (cc ^ 1)],
                        if matches!(op, Step::Check(_)) {
                            ASSERT
                        } else {
                            LIMIT
                        },
                    );
                }
                Step::If(s, yes, no) => {
                    let skip = self.unless(*s);
                    self.block(yes);
                    if no.is_empty() {
                        self.here(skip);
                    } else {
                        let end = self.forward(&[0xe9]);
                        self.here(skip);
                        self.block(no);
                        self.here(end);
                    }
                }
                Step::Loop(tests, repeat) => {
                    // Enter through the condition once. On subsequent iterations
                    // the last check branches directly back to the body.
                    let entry = self.forward(&[0xe9]);
                    let top = self.b.len();
                    self.block(repeat);
                    self.here(entry);
                    let ((last, condition), prefix) = tests.split_last().expect("loop test");
                    let mut exits = Vec::with_capacity(prefix.len());
                    for (check, s) in prefix {
                        self.block(check);
                        exits.push(self.unless(*s));
                    }
                    self.block(last);
                    let cc = self.condition(*condition);
                    let back = self.forward(&[0x0f, 0x80 | cc]);
                    self.patch(back, top);
                    for exit in exits {
                        self.here(exit);
                    }
                }
                Step::Text(offset, len) => {
                    self.reference(&[0x48, 0x8d, 0x35], DATA); // lea rsi,[rip+data]
                    self.emit(&[0x48, 0x81, 0xc6]);
                    self.word(*offset as i32);
                    self.emit(&[0xba]);
                    self.word(*len as i32);
                    self.reference(&[0xe8], WRITE);
                }
                Step::Number(s) => {
                    self.load(7, *s);
                    self.reference(&[0xe8], NUMBER);
                }
            }
        }
    }
    fn function(f: &Func) -> Self {
        let leaf = !opt::calls(&f.body);
        let mut code = Self {
            plan: native::Plan::new(f, leaf),
            ..Self::default()
        };
        let mut body = f.body.as_slice();
        if let Some((op, n, rest)) = code.plan.early_return(f) {
            if let Ok(imm) = i32::try_from(n) {
                code.immediate(7, 7, imm); // cmp rdi,imm
                code.emit(&[0x70 | (Self::cc(op) ^ 1), 4, 0x48, 0x89, 0xf8, 0xc3]);
                body = rest;
            }
        }
        code.emit(&[0x55, 0x48, 0x89, 0xe5]); // rbp frame
        let mut size = f.slots.div_ceil(2) * 16;
        // Probe each intervening guard page on large stack frames.
        while size >= 4096 {
            code.emit(&[0x48, 0x81, 0xec]);
            code.word(4096);
            code.emit(&[0xc6, 0x04, 0x24, 0]);
            size -= 4096;
        }
        if size != 0 {
            code.emit(&[0x48, 0x81, 0xec]);
            code.word(size as i32);
        }
        code.allocate(f, leaf);
        for (slot, reg) in ARGS.into_iter().take(f.params).enumerate() {
            code.mem(reg, slot, 0x89);
        }
        code.block(body);
        if !matches!(f.body.last(), Some(Step::Return(_))) {
            code.ret(None);
        }
        code
    }

    fn append(&mut self, part: Fragment) {
        let base = self.b.len();
        self.refs
            .extend(part.refs.into_iter().map(|(at, id)| (base + at, id)));
        self.emit(&part.bytes);
    }
    fn exit(&mut self, status: u8) {
        self.emit(&[0xbf, status, 0, 0, 0, 0xb8, 60, 0, 0, 0, 0x0f, 0x05]); // exit(status)
    }
    fn error(&mut self, message: &[u8]) -> usize {
        let start = self.b.len();
        let address = self.forward(&[0x48, 0x8d, 0x35]);
        self.emit(&[0xba]);
        self.word(message.len() as i32);
        self.emit(&[0xbf, 2, 0, 0, 0, 0xb8, 1, 0, 0, 0, 0x0f, 0x05]); // write(2,...)
        self.exit(1);
        self.here(address);
        self.emit(message);
        start
    }
    fn writer(&mut self) -> usize {
        let start = self.b.len();
        self.emit(&[0xbf, 1, 0, 0, 0, 0xb8, 1, 0, 0, 0, 0x0f, 0x05]); // write(1,rsi,rdx)
        self.emit(&[0x48, 0x83, 0xf8, 0xfc]); // retry EINTR
        let retry = self.forward(&[0x0f, 0x84]);
        self.patch(retry, start);
        self.emit(&[0x48, 0x85, 0xc0]);
        let failed = self.forward(&[0x0f, 0x8e]);
        self.emit(&[0x48, 0x01, 0xc6, 0x48, 0x29, 0xc2]); // advance past written bytes
        let more = self.forward(&[0x0f, 0x85]);
        self.patch(more, start);
        self.emit(&[0xc3]);
        self.here(failed);
        self.exit(1);
        start
    }
    fn number(&mut self) -> usize {
        let start = self.b.len();
        self.emit(&[0x48, 0x83, 0xec, 40, 0x48, 0x8d, 0x74, 0x24, 32]); // buffer end
        self.emit(&[
            0x48, 0x89, 0xf8, 0x48, 0x85, 0xff, 0x79, 3, 0x48, 0xf7, 0xd8,
        ]); // unsigned magnitude
        self.emit(&[0xb9, 10, 0, 0, 0]);
        let digit = self.b.len();
        self.emit(&[0x31, 0xd2, 0x48, 0xf7, 0xf1, 0x80, 0xc2, b'0']); // div rcx
        self.emit(&[0x48, 0xff, 0xce, 0x88, 0x16, 0x48, 0x85, 0xc0]); // *--rsi=dl
        let more = self.forward(&[0x0f, 0x85]);
        self.patch(more, digit);
        self.emit(&[
            0x48, 0x85, 0xff, 0x79, 6, 0x48, 0xff, 0xce, 0xc6, 0x06, b'-',
        ]);
        self.emit(&[0x48, 0x8d, 0x54, 0x24, 32, 0x48, 0x29, 0xf2]); // length
        self.reference(&[0xe8], WRITE);
        self.emit(&[0x48, 0x83, 0xc4, 40, 0xc3]);
        start
    }
}

pub(super) fn encode(unit: &Unit, backend: Backend, cache: &mut dyn CodeCache) -> Result<Vec<u8>> {
    let mut code = Code::default();
    if backend == Backend::Native {
        code.reference(&[0xe8], unit.entry.unwrap() as u32);
        code.exit(0);
    } else if backend == Backend::Pe {
        windows::entry(&mut code, unit.entry.unwrap() as u32);
    }
    let mut layout = vec![];
    for part in fragments("sysv9", &unit.functions, cache, |f| {
        let c = Code::function(f);
        Fragment {
            bytes: c.b,
            refs: c.refs,
        }
    }) {
        layout.push((code.b.len(), part.bytes.len()));
        code.append(part);
    }
    if backend == Backend::Pe {
        return windows::link(code, unit, &layout);
    }
    let needed = |id| code.refs.iter().any(|&(_, dest)| dest == id);
    let needs_assert = needed(ASSERT);
    let needs_arith = needed(ARITH);
    let write = (!unit.text.is_empty() || unit.numbers).then(|| code.writer());
    let number = unit.numbers.then(|| code.number());
    let arith = needs_arith.then(|| code.error(b"krygo: integer overflow or division by zero\n"));
    let assertion = needs_assert.then(|| code.error(b"krygo: assertion failed\n"));
    let limit = unit.arena.then(|| code.error(LIMIT_MESSAGE));
    let data = code.b.len();
    code.emit(&unit.text);
    if code.b.len() > i32::MAX as usize - 4096 {
        return Err(Pos {
            file: 0,
            line: 1,
            column: 1,
        }
        .error("E101", "image exceeds 2 GiB"));
    }
    let mut unresolved = vec![];
    for (at, id) in std::mem::take(&mut code.refs) {
        let address = match id {
            ARENA => elf::arena(code.b.len()),
            LIMIT => limit.unwrap(),
            DATA => data,
            WRITE => write.unwrap(),
            NUMBER => number.unwrap(),
            ARITH => arith.unwrap(),
            ASSERT => assertion.unwrap(),
            _ if unit.functions[id as usize].foreign => {
                unresolved.push((at, id as usize));
                continue;
            }
            _ => layout[id as usize].0,
        };
        code.patch(at, address);
    }
    Ok(if backend == Backend::Native {
        elf::executable(&code.b, unit.reservation())
    } else {
        elf::object(unit, &code.b, &layout, &unresolved)
    })
}

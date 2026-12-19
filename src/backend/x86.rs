//! System V x86-64. Keep hot slots in callee-saved registers for the whole
//! function. Their original frame slots store the incoming register values.
//! Other slots stay in memory. All call sites remain 16-byte aligned.
use super::*;

const WRITE: u32 = u32::MAX;
const NUMBER: u32 = WRITE - 1;
const DATA: u32 = WRITE - 2;
const ARITH: u32 = WRITE - 3;
const ASSERT: u32 = WRITE - 4;
const ARGS: [u8; 6] = [7, 6, 2, 1, 8, 9]; // rdi, rsi, rdx, rcx, r8, r9

#[derive(Default)]
struct Code {
    b: Vec<u8>,
    refs: Vec<(usize, u32)>,
    in_rax: Option<Slot>,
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
    fn allocate(&mut self, f: &Func) {
        let mut reads = vec![0; f.slots];
        opt::count_reads(&f.body, &mut reads, 1);
        let mut hot: Vec<_> = (0..f.slots).filter(|&s| reads[s] > 1).collect();
        hot.sort_by_key(|&s| std::cmp::Reverse(reads[s]));
        self.registers.resize(f.slots, None);
        // RBX, R12-R15 survive calls to both Krygo and external C functions.
        for (slot, reg) in hot.into_iter().zip([3, 12, 13, 14, 15]) {
            self.registers[slot] = Some(reg);
            self.saved.push((slot, reg));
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
    fn load(&mut self, reg: u8, slot: Slot) {
        if reg != 0 || self.in_rax != Some(slot) {
            self.mem(reg, slot, 0x8b);
        }
    }
    fn save(&mut self, slot: Slot) {
        self.mem(0, slot, 0x89);
        self.in_rax = Some(slot);
    }
    fn zero(&mut self, slot: Slot) {
        self.load(0, slot);
        self.emit(&[0x48, 0x85, 0xc0]);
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
    fn calc(&mut self, op: &str, l: Slot, r: Slot) {
        self.load(0, l);
        self.load(1, r);
        match op {
            "+" | "-" | "*" => {
                self.emit(match op {
                    "+" => &[0x48, 0x01, 0xc8],
                    "-" => &[0x48, 0x29, 0xc8],
                    _ => &[0x48, 0x0f, 0xaf, 0xc1],
                });
                self.reference(&[0x0f, 0x80], ARITH); // jo
            }
            "/" | "%" => {
                self.emit(&[0x48, 0x85, 0xc9]); // test rcx,rcx
                self.reference(&[0x0f, 0x84], ARITH);
                self.emit(&[0x48, 0x83, 0xf9, 0xff]); // cmp rcx,-1
                let safe = self.forward(&[0x0f, 0x85]);
                self.emit(&[0x48, 0xba]);
                self.emit(&i64::MIN.to_le_bytes());
                self.emit(&[0x48, 0x39, 0xd0]); // cmp rax,rdx
                self.reference(&[0x0f, 0x84], ARITH);
                self.here(safe);
                self.emit(&[0x48, 0x99, 0x48, 0xf7, 0xf9]); // cqo, idiv rcx
                if op == "%" {
                    self.emit(&[0x48, 0x89, 0xd0]);
                }
            }
            _ => {
                let condition = match op {
                    "==" => 0x94,
                    "!=" => 0x95,
                    "<" => 0x9c,
                    ">" => 0x9f,
                    "<=" => 0x9e,
                    ">=" => 0x9d,
                    _ => unreachable!(),
                };
                self.emit(&[
                    0x48, 0x39, 0xc8, 0x0f, condition, 0xc0, 0x48, 0x0f, 0xb6, 0xc0,
                ]);
            }
        }
    }
    fn block(&mut self, body: &Block) {
        // Only forward the result of a store in a straight-line block.
        // Back edges and control-flow joins can enter with a different RAX.
        self.in_rax = None;
        for op in body {
            match op {
                Step::Const(d, n) => {
                    if let Ok(imm) = u32::try_from(*n) {
                        self.emit(&[0xb8]);
                        self.emit(&imm.to_le_bytes());
                    } else {
                        self.emit(&[0x48, 0xb8]);
                        self.emit(&n.to_le_bytes());
                    }
                    self.save(*d);
                }
                Step::Copy(d, s) => {
                    self.load(0, *s);
                    self.save(*d);
                }
                Step::Calc(d, op, l, r) => {
                    self.calc(op, *l, *r);
                    self.save(*d);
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
                Step::Check(s) => {
                    self.zero(*s);
                    self.reference(&[0x0f, 0x84], ASSERT);
                }
                Step::If(s, yes, no) => {
                    self.zero(*s);
                    let skip = self.forward(&[0x0f, 0x84]);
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
                Step::Loop(check, s, repeat) => {
                    let top = self.b.len();
                    self.block(check);
                    self.zero(*s);
                    let exit = self.forward(&[0x0f, 0x84]);
                    self.block(repeat);
                    let back = self.forward(&[0xe9]);
                    self.patch(back, top);
                    self.here(exit);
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
        let mut code = Self::default();
        code.emit(&[0x55, 0x48, 0x89, 0xe5, 0x48, 0x81, 0xec]); // rbp frame
        code.word((f.slots.div_ceil(2) * 16) as i32);
        code.allocate(f);
        for (slot, reg) in ARGS.into_iter().take(f.params).enumerate() {
            code.mem(reg, slot, 0x89);
        }
        code.block(&f.body);
        if !matches!(f.body.last(), Some(Step::Return(_))) {
            code.ret(None);
        }
        code
    }

    // Cache unresolved function bodies, never absolute addresses. Relink on
    // every build, including when a changed callee has moved other symbols.
    fn pack(&self) -> Vec<u8> {
        let mut out = (self.refs.len() as u32).to_le_bytes().to_vec();
        for &(offset, id) in &self.refs {
            out.extend((offset as u32).to_le_bytes());
            out.extend(id.to_le_bytes());
        }
        out.extend(&self.b);
        out
    }
    fn unpack(data: &[u8], count: usize) -> Option<Self> {
        let mut words = data
            .chunks_exact(4)
            .map(|n| u32::from_le_bytes(n.try_into().unwrap()));
        let len = words.next()? as usize;
        let body = data.get(4 + len.checked_mul(8)?..)?;
        let mut refs = vec![];
        for _ in 0..len {
            let offset = words.next()? as usize;
            let id = words.next()?;
            if offset + 4 > body.len() || (id as usize >= count && id < ASSERT) {
                return None;
            }
            refs.push((offset, id));
        }
        Some(Self {
            b: body.to_vec(),
            refs,
            ..Self::default()
        })
    }
    fn append(&mut self, part: Self) {
        let base = self.b.len();
        self.refs
            .extend(part.refs.into_iter().map(|(at, id)| (base + at, id)));
        self.emit(&part.b);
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
    }
    let mut layout = vec![];
    for f in &unit.functions {
        if f.foreign {
            layout.push((0, 0));
            continue;
        }
        let key = cache.enabled().then(|| format!("sysv2:{f:?}"));
        let part = key
            .as_ref()
            .and_then(|k| cache.read(k.as_bytes()))
            .and_then(|bytes| Code::unpack(&bytes, unit.functions.len()))
            .unwrap_or_else(|| {
                let part = Code::function(f);
                if let Some(key) = key {
                    cache.write(key.as_bytes(), &part.pack());
                }
                part
            });
        layout.push((code.b.len(), part.b.len()));
        code.append(part);
    }
    let needed = |id| code.refs.iter().any(|&(_, dest)| dest == id);
    let needs_assert = needed(ASSERT);
    let needs_arith = needed(ARITH);
    let write = (!unit.text.is_empty() || unit.numbers).then(|| code.writer());
    let number = unit.numbers.then(|| code.number());
    let arith = needs_arith.then(|| code.error(b"krygo: integer overflow or division by zero\n"));
    let assertion = needs_assert.then(|| code.error(b"krygo: assertion failed\n"));
    let data = code.b.len();
    code.emit(&unit.text);
    if code.b.len() > i32::MAX as usize {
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
        elf::executable(&code.b)
    } else {
        elf::object(unit, &code.b, &layout, &unresolved)
    })
}

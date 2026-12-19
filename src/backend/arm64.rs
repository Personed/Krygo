//! AArch64 scalar encoder for Apple silicon. All calls use x0..x5 for
//! arguments, x0 for the result, and a 16-byte aligned stack. Never use x18.
use super::*;

const EXIT: u32 = ASSERT - 1;
const SYS_WRITE: u32 = ASSERT - 2;
const ERRNO: u32 = ASSERT - 3;

#[derive(Default)]
struct Code {
    part: Fragment,
    near: bool,
    guards: Vec<(usize, u32)>,
    registers: Vec<Option<u32>>,
    saved: Vec<(Slot, u32)>,
}

impl Code {
    fn pos(&self) -> usize {
        self.part.bytes.len()
    }
    fn emit(&mut self, word: u32) {
        self.part.bytes.extend(word.to_le_bytes());
    }
    fn set(&mut self, at: usize, word: u32) {
        self.part.bytes[at..at + 4].copy_from_slice(&word.to_le_bytes());
    }
    fn reference(&mut self, id: u32, op: u32) {
        self.part.refs.push((self.pos(), id));
        self.emit(op);
    }
    fn branch(&mut self, at: usize, to: usize, link: bool) {
        let op = if link { 0x94000000 } else { 0x14000000 };
        self.set(at, op | (((to as i64 - at as i64) / 4) as u32 & 0x03ffffff));
    }
    fn skip(&mut self) -> usize {
        let at = self.pos();
        self.emit(0);
        at
    }
    fn here(&mut self, at: usize) {
        self.branch(at, self.pos(), false);
    }
    fn call(&mut self, id: u32) {
        self.reference(id, 0x94000000);
    }
    // Conditional branches reach ±1 MiB. Use one local arithmetic
    // trampoline per ordinary function, keeping the hot path fall-through.
    // Oversize functions are re-encoded with long branches below.
    fn guard(&mut self, fail: u32) {
        if self.near {
            self.guards.push((self.pos(), fail));
            self.emit(0);
        } else {
            self.emit(0x54000040 | (fail ^ 1));
            self.reference(ARITH, 0x14000000);
        }
    }
    fn zero(&mut self, s: Slot) -> (usize, u32) {
        let r = self.operand(0, s);
        if !self.near {
            self.emit(0xb5000040 | r);
        }
        (self.skip(), r)
    }
    fn patch_zero(&mut self, (at, r): (usize, u32)) {
        if self.near {
            self.set(at, 0xb4000000 | (((self.pos() - at) as u32) << 3) | r);
        } else {
            self.here(at);
        }
    }
    fn constant(&mut self, rd: u32, value: u64) {
        for half in 0..4 {
            let bits = ((value >> (half * 16)) & 0xffff) as u32;
            if half == 0 || bits != 0 {
                let op = if half == 0 { 0xd2800000 } else { 0xf2800000 };
                self.emit(op | (half << 21) | (bits << 5) | rd);
            }
        }
    }
    fn frame(&mut self, slot: Slot, r: u32, load: bool) {
        // 12-bit scaled offset. For large frames address the containing
        // 32 KiB block through x8 before accessing the slot.
        let base = if slot < 4096 {
            31
        } else {
            self.emit(0x914003e8 | (((slot / 4096 * 8) as u32) << 10));
            8
        };
        let op = if load { 0xf9400000 } else { 0xf9000000 };
        self.emit(op | ((slot as u32 & 4095) << 10) | (base << 5) | r);
    }
    fn load(&mut self, rd: u32, s: Slot) {
        if let Some(r) = self.registers[s] {
            self.emit(0xaa0003e0 | (r << 16) | rd);
        } else {
            self.frame(s, rd, true);
        }
    }
    fn operand(&mut self, scratch: u32, s: Slot) -> u32 {
        if let Some(r) = self.registers[s] {
            r
        } else {
            self.frame(s, scratch, true);
            scratch
        }
    }
    fn save(&mut self, s: Slot, rs: u32) {
        if let Some(r) = self.registers[s] {
            if rs != r {
                self.emit(0xaa0003e0 | (rs << 16) | r);
            }
        } else {
            self.frame(s, rs, false);
        }
    }
    fn ret(&mut self, v: Option<Slot>) {
        if let Some(s) = v {
            self.load(0, s);
        } else {
            self.constant(0, 0);
        }
        for i in 0..self.saved.len() {
            let (s, r) = self.saved[i];
            self.frame(s, r, true);
        }
        self.emit(0x910003bf); // mov sp,x29
        self.emit(0xa8c17bfd); // ldp x29,x30,[sp],16
        self.emit(0xd65f03c0);
    }
    fn calc(&mut self, op: &str, d: Slot, l: Slot, r: Slot) {
        let a = self.operand(0, l);
        let b = self.operand(1, r);
        let rd = self.registers[d].unwrap_or(0);
        let pair = (a << 5) | (b << 16);
        match op {
            "+" | "-" => {
                let ins = if op == "+" { 0xab000000 } else { 0xeb000000 };
                self.emit(ins | pair | rd);
                self.guard(6); // vs
            }
            "*" => {
                self.emit(0x9b407c02 | pair); // smulh x2,a,b
                self.emit(0x9b007c00 | pair | rd);
                self.emit(0xeb80fc5f | (rd << 16)); // cmp x2,rd,asr #63
                self.guard(1); // ne
            }
            "/" | "%" => {
                self.emit(0xf100001f | (b << 5)); // cmp b,#0
                self.guard(0);
                self.emit(0xb100041f | (b << 5)); // cmn b,#1
                                                  // For b == -1, MIN is the sole value that overflows 0-a.
                                                  // Otherwise clear V, avoiding a branch on the divisor.
                self.emit(0xfa4003e0 | (a << 16)); // ccmp xzr,a,#0,eq
                self.guard(6);
                if op == "/" {
                    self.emit(0x9ac00c00 | pair | rd);
                } else {
                    self.emit(0x9ac00c02 | pair);
                    self.emit(0x9b008040 | (b << 16) | (a << 10) | rd); // msub rd,x2,b,a
                }
            }
            _ => {
                let cond = match op {
                    "==" => 0,
                    "!=" => 1,
                    ">=" => 10,
                    "<" => 11,
                    ">" => 12,
                    "<=" => 13,
                    _ => unreachable!(),
                };
                self.emit(0xeb00001f | pair);
                self.emit(0x9a9f07e0 | ((cond ^ 1) << 12) | rd);
            }
        }
        self.save(d, rd);
    }
    fn text(&mut self, fd: u64, offset: usize, len: usize) {
        self.reference(DATA, 0); // adrp x1, literals; add x1,x1,#lo12
        self.emit(0);
        if offset != 0 {
            self.constant(2, offset as u64);
            self.emit(0x8b020021);
        }
        self.constant(0, fd);
        self.constant(2, len as u64);
        self.call(WRITE);
    }
    fn block(&mut self, body: &Block) {
        for step in body {
            match step {
                Step::Const(d, n) => {
                    let r = self.registers[*d].unwrap_or(0);
                    self.constant(r, *n as u64);
                    self.save(*d, r);
                }
                Step::Copy(d, s) => {
                    let r = self.operand(0, *s);
                    self.save(*d, r);
                }
                Step::Calc(d, op, l, r) => self.calc(op, *d, *l, *r),
                Step::Call(d, id, args) => {
                    for (r, &s) in args.iter().enumerate() {
                        self.load(r as u32, s);
                    }
                    self.call(*id as u32);
                    if let Some(s) = d {
                        self.save(*s, 0);
                    }
                }
                Step::Return(v) => self.ret(*v),
                Step::If(s, yes, no) => {
                    let skip = self.zero(*s);
                    self.block(yes);
                    if no.is_empty() {
                        self.patch_zero(skip);
                    } else {
                        let end = self.skip();
                        self.patch_zero(skip);
                        self.block(no);
                        self.here(end);
                    }
                }
                Step::Loop(test, s, body) => {
                    let top = self.pos();
                    self.block(test);
                    let done = self.zero(*s);
                    self.block(body);
                    let back = self.skip();
                    self.branch(back, top, false);
                    self.patch_zero(done);
                }
                Step::Check(s) => {
                    self.load(0, *s);
                    self.emit(0xb5000040);
                    self.reference(ASSERT, 0x14000000);
                }
                Step::Text(offset, len) => self.text(1, *offset, *len),
                Step::Number(s) => {
                    self.load(0, *s);
                    self.call(NUMBER);
                }
            }
        }
    }
    fn function(f: &Func) -> Fragment {
        let c = Self::assemble(f, true);
        if c.pos() >= 1 << 20 {
            Self::assemble(f, false).part
        } else {
            c.part
        }
    }
    fn assemble(f: &Func, near: bool) -> Self {
        let mut c = Self {
            near,
            ..Self::default()
        };
        c.emit(0xa9bf7bfd);
        c.emit(0x910003fd);
        let mut size = f.slots.div_ceil(2) * 16;
        while size > 0 {
            let chunk = size.min(4080);
            c.emit(0xd10003ff | ((chunk as u32) << 10));
            size -= chunk;
        }
        let mut reads = vec![0; f.slots];
        opt::count_reads(&f.body, &mut reads, 1);
        // Leaf functions can use volatile registers without saving them.
        // Reserve x0..x5 for arguments and scratch, x8 for large frames.
        let mut hot: Vec<_> = (0..f.slots).filter(|&s| reads[s] != 0).collect();
        hot.sort_by_key(|&s| std::cmp::Reverse(reads[s]));
        c.registers.resize(f.slots, None);
        let mut hot = hot.into_iter();
        if !opt::calls(&f.body) {
            for r in [6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17] {
                let Some(s) = hot.next() else { break };
                c.registers[s] = Some(r);
            }
        }
        for (slot, r) in hot.take_while(|&s| reads[s] > 1).zip(19..=28) {
            c.frame(slot, r, false);
            c.registers[slot] = Some(r);
            c.saved.push((slot, r));
        }
        for slot in 0..f.params {
            c.save(slot, slot as u32);
        }
        c.block(&f.body);
        if !matches!(f.body.last(), Some(Step::Return(_))) {
            c.ret(None);
        }
        if !c.guards.is_empty() {
            let trap = c.pos();
            for (at, cond) in std::mem::take(&mut c.guards) {
                c.set(at, 0x54000000 | (((trap - at) as u32) << 3) | cond);
            }
            c.reference(ARITH, 0x14000000);
        }
        c
    }
    // x0 = fd, x1 = bytes, x2 = length. Save all three across libSystem.
    fn writer(&mut self) -> usize {
        let start = self.pos();
        self.emit(0xa9bd7bfd); // stp x29,x30,[sp,-48]!
        self.emit(0x910003fd);
        let again = self.pos();
        self.emit(0xa90107e0);
        self.emit(0xf90013e2);
        self.call(SYS_WRITE);
        self.emit(0xaa0003e3); // mov x3,x0
        self.emit(0xf100007f); // cmp x3,#0
        self.emit(0x5400004c); // b.gt +8
        let error = self.skip();
        self.emit(0xa94107e0);
        self.emit(0xf94013e2);
        self.emit(0x8b030021); // add x1,x1,x3
        self.emit(0xeb030042); // subs x2,x2,x3
        self.emit(0x54000040);
        let more = self.skip();
        self.branch(more, again, false);
        self.emit(0xa8c37bfd);
        self.emit(0xd65f03c0);
        self.here(error);
        let stalled = self.skip(); // b.eq failed
        self.call(ERRNO);
        self.emit(0xb9400000);
        self.emit(0x7100101f); // cmp w0,#EINTR
        let fatal = self.skip();
        self.emit(0xa94107e0);
        self.emit(0xf94013e2);
        let retry = self.skip();
        self.branch(retry, again, false);
        self.set(stalled, 0x54000000 | (((self.pos() - stalled) as u32) << 3));
        self.set(fatal, 0x54000001 | (((self.pos() - fatal) as u32) << 3));
        self.constant(0, 1);
        self.call(EXIT);
        start
    }
    fn number(&mut self) -> usize {
        let start = self.pos();
        self.emit(0xa9bd7bfd); // 32-byte digit buffer after frame record
        self.emit(0x910003fd);
        self.emit(0x9100c3e1); // add x1,sp,#48
        self.emit(0xaa0003e3);
        self.emit(0xf100001f);
        self.emit(0x5400004a); // b.ge +8
        self.emit(0xcb0003e0); // neg x0,x0, unsigned magnitude including MIN
        self.constant(4, 10);
        self.emit(0x9ac40805); // udiv x5,x0,x4
        self.emit(0x9b0480a6); // msub x6,x5,x4,x0
        self.emit(0x9100c0c6);
        self.emit(0x381ffc26); // strb w6,[x1,#-1]!
        self.emit(0xaa0503e0);
        self.emit(0xb5ffff60); // cbnz x0,-20
        self.emit(0xf100007f);
        self.emit(0x5400006a);
        self.constant(6, 45);
        self.emit(0x381ffc26);
        self.emit(0x9100c3e2);
        self.emit(0xcb010042);
        self.constant(0, 1);
        self.call(WRITE);
        self.emit(0xa8c37bfd);
        self.emit(0xd65f03c0);
        start
    }
    fn trap(&mut self, literals: &mut Vec<u8>, msg: &[u8]) -> usize {
        let start = self.pos();
        self.text(2, literals.len(), msg.len());
        literals.extend(msg);
        self.constant(0, 1);
        self.call(EXIT);
        start
    }
    // ADRP always uses 4 KiB pages, even with a 16 KiB VM page size.
    fn page(&mut self, at: usize, rd: u32, address: usize) {
        let delta = (address / 4096 - (macho::START + at) / 4096) as u32;
        self.set(
            at,
            0x90000000 | ((delta & 3) << 29) | ((delta >> 2) << 5) | rd,
        );
    }
}

pub(super) fn encode(unit: &Unit, cache: &mut dyn CodeCache) -> Result<Vec<u8>> {
    let too_large = || {
        Pos {
            file: 0,
            line: 1,
            column: 1,
        }
        .error("E101", "Mach-O exceeds the arm64 frame or branch range")
    };
    let mut c = Code::default();
    c.call(unit.entry.unwrap() as u32);
    c.constant(0, 0);
    c.call(EXIT);
    let mut offsets = vec![];
    for f in &unit.functions {
        if f.slots > 1 << 21 {
            return Err(too_large());
        }
        let part = fragment("arm64v2", f, unit.functions.len(), cache, || {
            Code::function(f)
        });
        let base = c.pos();
        offsets.push(base);
        c.part
            .refs
            .extend(part.refs.into_iter().map(|(at, id)| (base + at, id)));
        c.part.bytes.extend(part.bytes);
    }
    let mut literals = unit.text.clone();
    let writer = c.writer();
    let number = unit.numbers.then(|| c.number());
    let arith = c.trap(
        &mut literals,
        b"krygo: integer overflow or division by zero\n",
    );
    let assertion = c.trap(&mut literals, b"krygo: assertion failed\n");
    let stubs = c.pos();
    for index in 0..3 {
        c.emit(0);
        c.emit(0xf9400210 | (index << 10)); // ldr x16,[x16,#index*8]
        c.emit(0xd61f0200); // br x16
    }
    if c.pos() + literals.len() >= 1 << 27 {
        return Err(too_large());
    }
    let got = macho::got(c.pos() + literals.len());
    for index in 0..3 {
        c.page(stubs + index * 12, 16, got);
    }
    for (at, id) in std::mem::take(&mut c.part.refs) {
        let dst = match id {
            DATA => {
                let address = macho::START + c.pos();
                c.page(at, 1, address);
                c.set(at + 4, 0x91000021 | ((address as u32 & 4095) << 10));
                continue;
            }
            WRITE => writer,
            NUMBER => number.unwrap(),
            ARITH => arith,
            ASSERT => assertion,
            SYS_WRITE => stubs,
            EXIT => stubs + 12,
            ERRNO => stubs + 24,
            _ => offsets[id as usize],
        };
        c.branch(at, dst, c.part.bytes[at + 3] == 0x94);
    }
    Ok(macho::executable(&c.part.bytes, &literals))
}

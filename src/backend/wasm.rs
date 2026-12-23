//! Direct WebAssembly 1.0 encoder. Pure libraries have no imports.
//! Console programs import UTF-8 spans and signed 64-bit integer output.
use super::*;

fn unsigned(b: &mut Vec<u8>, mut n: usize) {
    while n >= 128 {
        b.push((n as u8 & 127) | 128);
        n >>= 7;
    }
    b.push(n as u8);
}
fn signed(b: &mut Vec<u8>, mut n: i64) {
    loop {
        let byte = (n as u8) & 127;
        n >>= 7;
        if (n == 0 && byte & 64 == 0) || (n == -1 && byte & 64 != 0) {
            b.push(byte);
            break;
        }
        b.push(byte | 128);
    }
}
fn data(b: &mut Vec<u8>, v: &[u8]) {
    unsigned(b, v.len());
    b.extend(v);
}
fn section(b: &mut Vec<u8>, id: u8, v: &[u8]) {
    b.push(id);
    data(b, v);
}
fn import(buf: &mut Vec<u8>, name: &str, id: usize) {
    data(buf, b"krygo");
    data(buf, name.as_bytes());
    buf.push(0);
    unsigned(buf, id);
}
pub(super) fn module(unit: &Unit, cache: &mut dyn CodeCache) -> Vec<u8> {
    let mut output = b"\0asm\x01\0\0\0".to_vec();
    let has_text = unit.console;
    let arena = unit.text.len().next_multiple_of(8);
    let base = usize::from(has_text) + usize::from(unit.numbers);
    let mut types = vec![];
    unsigned(&mut types, base + unit.functions.len());
    let mut imports = vec![];
    unsigned(&mut imports, base);
    if has_text {
        types.extend([0x60, 2, 0x7f, 0x7f, 0]);
        import(&mut imports, "write", 0);
    }
    if unit.numbers {
        types.extend([0x60, 1, 0x7e, 0]);
        import(&mut imports, "integer", usize::from(has_text));
    }
    let mut decls = vec![];
    unsigned(&mut decls, unit.functions.len());
    let mut exports = vec![];
    unsigned(
        &mut exports,
        unit.functions.iter().filter(|f| f.export).count() + usize::from(has_text),
    );
    if has_text {
        data(&mut exports, b"memory");
        exports.extend([2, 0]);
    }
    let mut code = vec![];
    unsigned(&mut code, unit.functions.len());
    for (id, f) in unit.functions.iter().enumerate() {
        types.push(0x60);
        unsigned(&mut types, f.params);
        types.resize(types.len() + f.params, 0x7e);
        types.push(u8::from(f.result));
        if f.result {
            types.push(0x7e);
        }
        unsigned(&mut decls, base + id);
        if f.export {
            data(&mut exports, f.name.as_bytes());
            exports.push(0);
            unsigned(&mut exports, base + id);
        }
        let key = cache
            .enabled()
            .then(|| format!("wasm3:{base}:{has_text}:{arena}:{f:?}"));
        let body = key
            .as_ref()
            .and_then(|k| cache.read(k.as_bytes()))
            .unwrap_or_else(|| {
                let mut cx = Encoder {
                    b: vec![1],
                    base,
                    temp: f.slots,
                    arena,
                };
                unsigned(&mut cx.b, f.slots - f.params + 1);
                cx.b.push(0x7e);
                cx.block(&f.body);
                // Values return explicitly. The end of a returning function is
                // unreachable even when both branches of an if have returned.
                if f.result {
                    cx.b.push(0x00);
                }
                cx.b.push(0x0b);
                if let Some(k) = key {
                    cache.write(k.as_bytes(), &cx.b);
                }
                cx.b
            });
        data(&mut code, &body);
    }
    section(&mut output, 1, &types);
    if base > 0 {
        section(&mut output, 2, &imports);
    }
    section(&mut output, 3, &decls);
    if !unit.text.is_empty() || unit.arena {
        // Allocate only the literal segment and the arena header up front.
        // The allocator grows in 64 KiB pages up to the requested bound.
        let mut memory = vec![1, u8::from(unit.arena)];
        let size = arena
            + if unit.arena {
                unit.header() as usize
            } else {
                0
            };
        unsigned(&mut memory, size.div_ceil(65536));
        if unit.arena {
            unsigned(&mut memory, (arena + unit.reservation()).div_ceil(65536));
        }
        section(&mut output, 5, &memory);
    }
    section(&mut output, 7, &exports);
    section(&mut output, 10, &code);
    if !unit.text.is_empty() {
        let mut span = vec![1, 0, 0x41, 0, 0x0b];
        data(&mut span, &unit.text);
        section(&mut output, 11, &span);
    }
    output
}

struct Encoder {
    b: Vec<u8>,
    base: usize,
    temp: Slot,
    arena: usize,
}
impl Encoder {
    fn get(&mut self, slot: Slot) {
        self.b.push(0x20);
        unsigned(&mut self.b, slot);
    }
    fn set(&mut self, slot: Slot) {
        self.b.push(0x21);
        unsigned(&mut self.b, slot);
    }
    fn number(&mut self, value: i64) {
        self.b.push(0x42);
        signed(&mut self.b, value);
    }
    fn test(&mut self, slot: Slot) {
        self.get(slot);
        self.b.extend([0x50, 0x45]); // i64.eqz, i32.eqz
    }
    fn trap_if(&mut self) {
        self.b.extend([0x04, 0x40, 0x00, 0x0b]);
    }
    fn calc(&mut self, d: Slot, op: &str, a: Slot, b: Slot) {
        if op == "reserve" {
            // Required pages = ceil((arena + header + next) / 65536).
            // The allocator has already verified the byte limit.
            self.get(a);
            self.get(b);
            self.b.push(0x7c);
            self.number((self.arena + 65535) as i64);
            self.b.push(0x7c);
            self.number(16);
            self.b.push(0x88); // i64.shr_u
            self.set(d);
            self.get(d);
            self.b.extend([0xa7, 0x3f, 0, 0x4b, 0x04, 0x40]); // if required > memory.size
            self.get(d);
            self.b
                .extend([0xa7, 0x3f, 0, 0x6b, 0x40, 0, 0x41, 0x7f, 0x46]); // memory.grow(delta) == -1
            self.trap_if();
            self.b.push(0x0b);
            return;
        }
        if op.starts_with('f') {
            self.get(a);
            self.b.push(0xbf); // f64.reinterpret_i64
            if op != "fneg" {
                self.get(b);
                self.b.push(0xbf);
            }
            let ins = match op {
                "fneg" => 0x9a,
                "f+" => 0xa0,
                "f-" => 0xa1,
                "f*" => 0xa2,
                "f/" => 0xa3,
                "f==" => 0x61,
                "f!=" => 0x62,
                "f<" => 0x63,
                "f>" => 0x64,
                "f<=" => 0x65,
                "f>=" => 0x66,
                _ => unreachable!(),
            };
            self.b.extend([ins, if ins < 0x70 { 0xad } else { 0xbd }]);
            self.set(d);
            return;
        }
        if op == "normalize" {
            self.test(a);
            self.b.push(0xad);
            self.set(d);
            return;
        }
        if op == "%" {
            // rem_s is defined for MIN % -1, while checked_rem rejects it.
            self.get(a);
            self.number(i64::MIN);
            self.b.push(0x51);
            self.get(b);
            self.number(-1);
            self.b.extend([0x51, 0x71]);
            self.trap_if();
        }
        self.get(a);
        self.get(b);
        self.b.push(match op {
            "+" => 0x7c,
            "-" => 0x7d,
            "*" => 0x7e,
            "/" => 0x7f,
            "%" => 0x81,
            "==" => 0x51,
            "!=" => 0x52,
            "<" => 0x53,
            ">" => 0x55,
            "<=" => 0x57,
            ">=" => 0x59,
            _ => unreachable!(),
        });
        match op {
            "+" | "-" => {
                self.set(self.temp);
                // Overflow is a change of sign relative to both operands
                // for add, or to the minuend with differing signs for sub.
                self.get(a);
                self.get(self.temp);
                self.b.push(0x85);
                self.get(b);
                self.get(if op == "+" { self.temp } else { a });
                self.b.extend([0x85, 0x83]);
                self.number(0);
                self.b.push(0x53);
                self.trap_if();
                self.get(self.temp);
            }
            "*" => {
                self.set(self.temp);
                self.test(a);
                self.b.extend([0x04, 0x40]);
                self.get(self.temp);
                self.get(a);
                self.b.push(0x7f);
                self.get(b);
                self.b.push(0x52);
                self.trap_if();
                self.b.push(0x0b);
                self.get(self.temp);
            }
            "/" | "%" => {}         // division traps on zero and signed overflow
            _ => self.b.push(0xad), // i64.extend_i32_u
        }
        self.set(d);
    }
    fn block(&mut self, block: &Block) {
        for op in block {
            match op {
                Step::Const(d, n) => {
                    self.number(*n);
                    self.set(*d);
                }
                Step::Copy(d, s) => {
                    self.get(*s);
                    self.set(*d);
                }
                Step::Calc(d, op, a, b) => self.calc(*d, op, *a, *b),
                Step::Call(d, id, args) => {
                    for slot in args {
                        self.get(*slot);
                    }
                    self.b.push(0x10);
                    unsigned(&mut self.b, self.base + id);
                    if let Some(slot) = d {
                        self.set(*slot);
                    }
                }
                Step::Return(value) => {
                    if let Some(s) = value {
                        self.get(*s);
                    }
                    self.b.push(0x0f);
                }
                Step::If(s, yes, no) => {
                    self.test(*s);
                    self.b.extend([0x04, 0x40]);
                    self.block(yes);
                    if !no.is_empty() {
                        self.b.push(0x05);
                        self.block(no);
                    }
                    self.b.push(0x0b);
                }
                Step::Select(d, s, yes, no) => {
                    self.get(*yes);
                    self.get(*no);
                    self.test(*s);
                    self.b.push(0x1b); // select
                    self.set(*d);
                }
                Step::Loop(tests, repeat) => {
                    self.b.extend([0x02, 0x40, 0x03, 0x40]);
                    for (check, s) in tests {
                        self.block(check);
                        self.get(*s);
                        self.b.extend([0x50, 0x0d, 1]); // break when false
                    }
                    self.block(repeat);
                    self.b.extend([0x0c, 0, 0x0b, 0x0b]);
                }
                Step::Address(d, address) => {
                    let offset = match address {
                        Address::Literal(offset) => *offset,
                        Address::Arena => self.arena,
                    };
                    self.number(offset as i64);
                    self.set(*d);
                }
                Step::Load(d, ptr, width) => {
                    self.get(*ptr);
                    self.b.push(0xa7); // i32.wrap_i64
                    self.b.extend(match width {
                        Width::Byte => [0x31, 0, 0], // i64.load8_u
                        Width::Word => [0x29, 3, 0],
                    });
                    self.set(*d);
                }
                Step::Store(ptr, v, width) => {
                    self.get(*ptr);
                    self.b.push(0xa7);
                    self.get(*v);
                    self.b.extend(match width {
                        Width::Byte => [0x3c, 0, 0], // i64.store8
                        Width::Word => [0x37, 3, 0],
                    });
                }
                Step::Span(ptr, len) => {
                    self.get(*ptr);
                    self.b.push(0xa7);
                    self.get(*len);
                    self.b.extend([0xa7, 0x10, 0]);
                }
                Step::Check(s) | Step::Capacity(s) => {
                    self.get(*s);
                    self.b.push(0x50);
                    self.trap_if();
                }
                Step::Text(offset, len) => {
                    self.b.push(0x41);
                    signed(&mut self.b, *offset as i64);
                    self.b.push(0x41);
                    signed(&mut self.b, *len as i64);
                    self.b.extend([0x10, 0]);
                }
                Step::Number(slot) => {
                    self.get(*slot);
                    self.b.push(0x10);
                    unsigned(&mut self.b, self.base - 1);
                }
            }
        }
    }
}

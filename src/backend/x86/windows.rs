//! PE32+ console images. Krygo functions keep the private x86 calling
//! convention. Only the entry point and the kernel32 bridge use the Win64 ABI.
use super::*;

const EXIT: u32 = LIMIT - 1;
const HANDLE: u32 = LIMIT - 2;
const FILE: u32 = LIMIT - 3;
const TEXT: usize = 4096;
const IAT: usize = 72;

pub(super) fn entry(c: &mut Code, main: u32) {
    c.emit(&[0x48, 0x83, 0xec, 40]); // alignment and 32 bytes of home space
    c.reference(&[0xe8], main);
    c.emit(&[0x31, 0xc9]);
    c.reference(&[0xff, 0x15], EXIT);
}

fn failed(c: &mut Code) {
    c.emit(&[0xb9, 1, 0, 0, 0]);
    c.reference(&[0xff, 0x15], EXIT);
}

fn writer(c: &mut Code) -> (usize, usize) {
    let stdout = c.b.len();
    c.emit(&[0xb9]);
    c.word(-11); // STD_OUTPUT_HANDLE
    let write = c.b.len();
    // The OS preserves RSI and RDI. Keep the buffer and remaining length
    // there across calls. Stack offsets 32, 40 and 48 hold OVERLAPPED (null),
    // the byte count returned by WriteFile, and the handle respectively.
    c.emit(&[0x48, 0x83, 0xec, 56, 0x89, 0xd7]); // mov edi,edx
    c.reference(&[0xff, 0x15], HANDLE);
    c.emit(&[
        0x48, 0x89, 0x44, 0x24, 48, 0x48, 0xc7, 0x44, 0x24, 32, 0, 0, 0, 0,
    ]);
    let again = c.b.len();
    c.emit(&[
        0x48, 0x8b, 0x4c, 0x24, 48, 0x48, 0x89, 0xf2, 0x41, 0x89, 0xf8, 0x4c, 0x8d, 0x4c, 0x24, 40,
    ]);
    c.reference(&[0xff, 0x15], FILE);
    c.emit(&[0x85, 0xc0]);
    let error = c.forward(&[0x0f, 0x84]);
    c.emit(&[0x8b, 0x44, 0x24, 40, 0x85, 0xc0]);
    let stalled = c.forward(&[0x0f, 0x84]);
    c.emit(&[0x48, 0x01, 0xc6, 0x29, 0xc7]); // add rsi,rax; sub edi,eax
    let more = c.forward(&[0x0f, 0x85]);
    c.patch(more, again);
    c.emit(&[0x48, 0x83, 0xc4, 56, 0xc3]);
    c.here(error);
    c.here(stalled);
    failed(c);
    (stdout, write)
}

fn trap(c: &mut Code, write: usize, msg: &[u8]) -> usize {
    let start = c.b.len();
    let ptr = c.forward(&[0x48, 0x8d, 0x35]);
    c.emit(&[0xba]);
    c.word(msg.len() as i32);
    c.emit(&[0xb9]);
    c.word(-12); // STD_ERROR_HANDLE
    let call = c.forward(&[0xe8]);
    c.patch(call, write);
    c.emit(&[0x48, 0x83, 0xec, 32]); // reached via branch with aligned RSP
    failed(c);
    c.here(ptr);
    c.emit(msg);
    start
}

pub(super) fn link(mut c: Code, unit: &Unit, layout: &[(usize, usize)]) -> Result<Vec<u8>> {
    let (stdout, write) = writer(&mut c);
    let number = unit.numbers.then(|| c.number());
    let arith = trap(
        &mut c,
        write,
        b"krygo: integer overflow or division by zero\n",
    );
    let assertion = trap(&mut c, write, b"krygo: assertion failed\n");
    let limit = unit.arena.then(|| trap(&mut c, write, LIMIT_MESSAGE));
    let data = c.b.len();
    c.emit(&unit.text);
    if c.b.len() > i32::MAX as usize - 16384 {
        return Err(Pos {
            file: 0,
            line: 1,
            column: 1,
        }
        .error("E101", "PE image exceeds rel32 range"));
    }
    let imports = c.b.len().next_multiple_of(4096);
    for (at, id) in std::mem::take(&mut c.refs) {
        let target = match id {
            EXIT | HANDLE | FILE => imports + IAT + 8 * (EXIT - id) as usize,
            DATA => data,
            ARENA => imports + 8192,
            LIMIT => limit.unwrap(),
            WRITE => stdout,
            NUMBER => number.unwrap(),
            ARITH => arith,
            ASSERT => assertion,
            _ => layout[id as usize].0,
        };
        c.patch(at, target);
    }
    Ok(image(&c.b, TEXT + imports, unit.arena))
}

fn put(buf: &mut [u8], at: usize, value: usize) {
    buf[at..at + 4].copy_from_slice(&(value as u32).to_le_bytes());
}

fn image(code: &[u8], idata: usize, arena: bool) -> Vec<u8> {
    let start = if arena { 1024 } else { 512 };
    let zero_fill = if arena { ARENA_SIZE } else { 0 };
    let reloc = idata + 4096;
    let raw = code.len().next_multiple_of(512);
    let mut out = vec![0; start + raw + 1024];
    out[..2].copy_from_slice(b"MZ");
    put(&mut out, 60, 128);
    out[128..132].copy_from_slice(b"PE\0\0");
    put(&mut out, 132, if arena { 0x00048664 } else { 0x00038664 }); // AMD64
    put(&mut out, 148, 0x002200f0); // executable, large addresses, 240-byte header
    let h = &mut out[152..392];
    put(h, 0, 0x000e020b); // PE32+
    put(h, 4, raw);
    put(h, 8, 1024);
    put(h, 12, zero_fill);
    put(h, 16, TEXT);
    put(h, 20, TEXT);
    h[24..32].copy_from_slice(&0x140000000u64.to_le_bytes());
    put(h, 32, 4096);
    put(h, 36, 512);
    put(h, 40, 6);
    put(h, 48, 6);
    put(h, 56, reloc + 4096 + zero_fill);
    put(h, 60, start);
    put(h, 68, 0x01600003); // high entropy, ASLR, NX, console
    put(h, 72, 8 << 20);
    put(h, 80, 4096);
    put(h, 88, 1 << 20);
    put(h, 96, 4096);
    put(h, 108, 16);
    for (index, address, size) in [(1, idata, 40), (5, reloc, 12), (12, idata + IAT, 32)] {
        put(h, 112 + index * 8, address);
        put(h, 116 + index * 8, size);
    }
    for (i, (name, va, size, offset, flags)) in [
        (".text", TEXT, code.len(), start, 0x60000020),
        (".idata", idata, 512, start + raw, 0xc0000040),
        (".reloc", reloc, 12, start + 512 + raw, 0x42000040),
    ]
    .iter()
    .enumerate()
    {
        let s = &mut out[392 + i * 40..];
        s[..name.len()].copy_from_slice(name.as_bytes());
        put(s, 8, *size);
        put(s, 12, *va);
        put(s, 16, size.next_multiple_of(512));
        put(s, 20, *offset);
        put(s, 36, *flags);
    }
    if arena {
        let s = &mut out[392 + 3 * 40..];
        s[..4].copy_from_slice(b".bss");
        put(s, 8, zero_fill);
        put(s, 12, reloc + 4096);
        put(s, 36, 0xc0000080); // read/write, uninitialized
    }
    out[start..start + code.len()].copy_from_slice(code);
    let d = &mut out[start + raw..];
    // One import descriptor, null descriptor, lookup and address tables.
    put(d, 0, idata + 40);
    put(d, 12, idata + 104);
    put(d, 16, idata + IAT);
    d[104..116].copy_from_slice(b"KERNEL32.dll");
    let mut name = 118;
    for (i, symbol) in ["ExitProcess", "GetStdHandle", "WriteFile"]
        .iter()
        .enumerate()
    {
        put(d, 40 + i * 8, idata + name);
        put(d, IAT + i * 8, idata + name);
        d[name + 2..name + 2 + symbol.len()].copy_from_slice(symbol.as_bytes());
        name += (symbol.len() + 3).next_multiple_of(2);
    }
    // Position-independent code needs only an ABSOLUTE padding block.
    put(d, 512, TEXT);
    put(d, 516, 12);
    out
}

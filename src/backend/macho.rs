//! Deterministic, position-independent arm64 Mach-O executables.
//! dyld binds the three libSystem pointers before invoking LC_MAIN.
use sha2::{Digest, Sha256};

const BASE: u64 = 1 << 32;
pub(super) const PAGE: usize = 16 * 1024;
pub(super) const START: usize = 4096;
const IMPORTS: [&str; 3] = ["_write", "_exit", "___error"];

pub(super) fn got(size: usize) -> usize {
    (START + size).next_multiple_of(PAGE)
}

fn u32le(v: &mut Vec<u8>, n: usize) {
    v.extend((n as u32).to_le_bytes());
}
fn words(v: &mut Vec<u8>, values: &[usize]) {
    for &n in values {
        u32le(v, n)
    }
}
fn name(v: &mut Vec<u8>, s: &str) {
    let end = v.len() + 16;
    v.extend(s.as_bytes());
    v.resize(end, 0);
}
struct Section {
    name: &'static str,
    offset: usize,
    size: usize,
    align: usize,
    flags: usize,
}

fn segment(
    v: &mut Vec<u8>,
    seg: &str,
    offset: usize,
    size: usize,
    prot: usize,
    sections: &[Section],
    arena: usize,
) {
    words(v, &[0x19, 72 + 80 * sections.len()]);
    name(v, seg);
    let (addr, vm_size) = if seg == "__PAGEZERO" {
        (0, BASE)
    } else {
        let shift = if seg == "__LINKEDIT" { arena } else { 0 };
        let extra = if seg == "__DATA" { arena } else { 0 };
        (
            BASE + (offset + shift) as u64,
            (size.next_multiple_of(PAGE) + extra) as u64,
        )
    };
    for n in [addr, vm_size, offset as u64, size as u64] {
        v.extend(n.to_le_bytes());
    }
    words(v, &[prot, prot, sections.len(), 0]);
    for s in sections {
        name(v, s.name);
        name(v, seg);
        v.extend((BASE + s.offset as u64).to_le_bytes());
        v.extend((s.size as u64).to_le_bytes());
        let file_offset = if s.flags == 1 { 0 } else { s.offset };
        words(v, &[file_offset, s.align, 0, 0, s.flags, 0, 0, 0]);
    }
}

fn load(v: &mut Vec<u8>, cmd: usize, path: &str) {
    let prefix = if cmd == 0xc { 24 } else { 12 };
    let len = (prefix + path.len() + 1).next_multiple_of(8);
    let end = v.len() + len;
    words(v, &[cmd, len, prefix]);
    if prefix == 24 {
        words(v, &[0, 0x10000, 0x10000]);
    }
    v.extend(path.as_bytes());
    v.resize(end, 0);
}

// SuperBlob + CodeDirectory v0x20400, big endian. Use a stable identifier
// so renaming or copying the output never changes its page hashes.
const ID: &[u8] = b"krygo\0";
const HASH_OFFSET: usize = 88 + ID.len();
fn signature_size(limit: usize) -> usize {
    20 + HASH_OFFSET + limit.div_ceil(4096) * 32
}
fn sign(out: &mut Vec<u8>, text_size: usize) {
    let limit = out.len();
    let size = signature_size(limit);
    for n in [
        0xfade0cc0,
        size,
        1,
        0,
        20,
        0xfade0c02,
        size - 20,
        0x20400,
        0x20002,
        HASH_OFFSET,
        88,
        0,
        limit.div_ceil(4096),
        limit,
        0x2002000c,
        0,
        0,
        0,
        0,
    ] {
        out.extend((n as u32).to_be_bytes());
    }
    for n in [0, 0, text_size as u64, 1] {
        out.extend(n.to_be_bytes());
    }
    out.extend(ID);
    for at in (0..limit).step_by(4096) {
        let digest = Sha256::digest(&out[at..limit.min(at + 4096)]);
        out.extend(digest);
    }
    debug_assert_eq!(out.len(), limit + size);
}

pub(super) fn executable(code: &[u8], literals: &[u8], has_arena: bool) -> Vec<u8> {
    let arena = if has_arena { super::ARENA_SIZE } else { 0 };
    let data = got(code.len() + literals.len());
    let link = data + PAGE;
    // BIND_OPCODE: libSystem (ordinal 1), pointer, segment 2 + 0.
    let mut info = vec![0x11, 0x51, 0x72, 0];
    for sym in IMPORTS {
        info.push(0x40);
        info.extend(sym.as_bytes());
        info.extend([0, 0x90]); // symbol terminator, bind and advance
    }
    info.push(0);
    info.resize(info.len().next_multiple_of(8), 0);
    let bind_size = info.len();
    let symtab = link + info.len();
    let mut strings = vec![0];
    for sym in IMPORTS {
        u32le(&mut info, strings.len());
        words(&mut info, &[0x01000001, 0, 0]); // N_UNDF | N_EXT, ordinal 1
        strings.extend(sym.as_bytes());
        strings.push(0);
    }
    let indirect = link + info.len();
    words(&mut info, &[0, 1, 2]);
    let strtab = link + info.len();
    info.extend(strings);
    info.resize(info.len().next_multiple_of(16), 0);
    let limit = link + info.len();
    let sig = signature_size(limit);

    // Emit load commands into their final buffer. Once the last command
    // is present, backfill sizeofcmds in the 64-bit Mach header.
    let mut out = Vec::with_capacity(limit + sig);
    words(&mut out, &[0xfeedfacf, 0x0100000c, 0, 2, 13]);
    let sizeofcmds = out.len();
    words(&mut out, &[0, 0x200085, 0]);
    let commands_start = out.len();
    segment(&mut out, "__PAGEZERO", 0, 0, 0, &[], 0);
    segment(
        &mut out,
        "__TEXT",
        0,
        data,
        5,
        &[
            Section {
                name: "__text",
                offset: START,
                size: code.len(),
                align: 2,
                flags: 0x80000400,
            },
            Section {
                name: "__const",
                offset: START + code.len(),
                size: literals.len(),
                align: 0,
                flags: 0,
            },
        ],
        0,
    );
    let mut writable = vec![Section {
        name: "__got",
        offset: data,
        size: 8 * IMPORTS.len(),
        align: 3,
        flags: 6,
    }];
    if has_arena {
        writable.push(Section {
            name: "__bss",
            offset: data + PAGE,
            size: arena,
            align: 3,
            flags: 1,
        });
    }
    segment(&mut out, "__DATA", data, PAGE, 3, &writable, arena);
    segment(
        &mut out,
        "__LINKEDIT",
        link,
        info.len() + sig,
        1,
        &[],
        arena,
    );
    words(
        &mut out,
        &[0x80000022, 48, 0, 0, link, bind_size, 0, 0, 0, 0, 0, 0],
    ); // LC_DYLD_INFO_ONLY
    words(
        &mut out,
        &[2, 24, symtab, IMPORTS.len(), strtab, limit - strtab],
    ); // LC_SYMTAB
    words(
        &mut out,
        &[
            0xb,
            80,
            0,
            0,
            0,
            0,
            0,
            IMPORTS.len(),
            0,
            0,
            0,
            0,
            0,
            0,
            indirect,
            IMPORTS.len(),
            0,
            0,
            0,
            0,
        ],
    );
    load(&mut out, 0xe, "/usr/lib/dyld");
    words(&mut out, &[0x1b, 24]);
    let mut uuid = Sha256::new()
        .chain_update(code)
        .chain_update(literals)
        .finalize();
    uuid[6] = (uuid[6] & 15) | 0x50;
    uuid[8] = (uuid[8] & 63) | 0x80;
    out.extend(&uuid[..16]);
    words(&mut out, &[0x32, 24, 1, 0xb0000, 0xb0000, 0]); // macOS 11+
    words(&mut out, &[0x80000028, 24, START, 0, 0, 0]); // LC_MAIN
    load(&mut out, 0xc, "/usr/lib/libSystem.B.dylib");
    words(&mut out, &[0x1d, 16, limit, sig]);

    let command_bytes = (out.len() - commands_start) as u32;
    out[sizeofcmds..sizeofcmds + 4].copy_from_slice(&command_bytes.to_le_bytes());
    assert!(out.len() <= START);
    out.resize(START, 0);
    out.extend(code);
    out.extend(literals);
    out.resize(link, 0);
    out.extend(info);
    sign(&mut out, data);
    out
}

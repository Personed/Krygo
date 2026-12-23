//! ELF64 little-endian images for Linux x86-64. Direct executables have
//! immutable code, optional zero-fill storage and a non-executable stack.
use super::*;
use std::fmt::Write;
const BASE: u64 = 0x400000;

fn elf_header(executable: bool, section_offset: u64, arena: bool) -> Vec<u8> {
    let mut out = b"\x7fELF\x02\x01\x01\0\0\0\0\0\0\0\0\0".to_vec();
    out.extend([if executable { 2 } else { 1 }, 0, 62, 0, 1, 0, 0, 0]);
    let count = 2 + u8::from(arena);
    let entry = if executable {
        BASE + 64 + u64::from(count) * 56
    } else {
        0
    };
    out.extend(entry.to_le_bytes());
    out.extend((if executable { 64u64 } else { 0 }).to_le_bytes());
    out.extend(section_offset.to_le_bytes());
    out.extend([0, 0, 0, 0, 64, 0]);
    if executable {
        out.extend([56, 0, count, 0, 0, 0, 0, 0, 0, 0]);
    } else {
        out.extend([0, 0, 0, 0, 64, 0, 7, 0, 5, 0]);
    }
    out
}
const WITH_ARENA: usize = 64 + 3 * 56;
pub(super) fn arena(size: usize) -> usize {
    (WITH_ARENA + size).next_multiple_of(4096) - WITH_ARENA
}
pub(super) fn executable(text: &[u8], arena_size: usize) -> Vec<u8> {
    let has_arena = arena_size > 0;
    let mut out = elf_header(true, 0, has_arena);
    let size = (if has_arena { WITH_ARENA } else { 176 } + text.len()) as u64;
    out.extend([1, 0, 0, 0, 5, 0, 0, 0]); // PT_LOAD, PF_R | PF_X
    for field in [0, BASE, BASE, size, size, 4096] {
        out.extend(field.to_le_bytes());
    }
    if has_arena {
        let address = BASE + (WITH_ARENA + arena(text.len())) as u64;
        out.extend([1, 0, 0, 0, 6, 0, 0, 0]); // PT_LOAD, PF_R | PF_W
        for field in [0, address, address, 0, arena_size as u64, 4096] {
            out.extend(field.to_le_bytes());
        }
    }
    out.extend([0x51, 0xe5, 0x74, 0x64, 6, 0, 0, 0]); // PT_GNU_STACK, PF_R | PF_W
    out.extend([0; 48]);
    out.extend(text);
    out
}

fn name(table: &mut Vec<u8>, s: &str) -> u32 {
    let offset = table.len() as u32;
    table.extend(s.as_bytes());
    table.push(0);
    offset
}

struct Section<'a> {
    kind: u32,
    flags: u64,
    link: u32,
    info: u32,
    align: u64,
    stride: u64,
    data: &'a [u8],
}

pub(super) fn object(
    unit: &Unit,
    text: &[u8],
    layout: &[(usize, usize)],
    unresolved: &[(usize, usize)],
) -> Vec<u8> {
    let mut strings = vec![0];
    let mut symbols = vec![0; 24]; // STN_UNDEF
    let mut indices = vec![0u64; unit.functions.len()];
    for (i, f) in unit.functions.iter().enumerate() {
        if !f.export && !f.foreign {
            continue;
        }
        indices[i] = (symbols.len() / 24) as u64;
        symbols.extend(name(&mut strings, &f.name).to_le_bytes());
        symbols.extend([0x12, 0, if f.foreign { 0 } else { 1 }, 0]); // STB_GLOBAL, STT_FUNC
        symbols.extend((layout[i].0 as u64).to_le_bytes());
        symbols.extend((layout[i].1 as u64).to_le_bytes());
    }
    let mut relocations = vec![];
    for &(position, id) in unresolved {
        relocations.extend((position as u64).to_le_bytes());
        relocations.extend(((indices[id] << 32) | 4).to_le_bytes()); // R_X86_64_PLT32
        relocations.extend((-4i64).to_le_bytes());
    }
    let mut labels = vec![0];
    let names = [
        ".text",
        ".rela.text",
        ".symtab",
        ".strtab",
        ".shstrtab",
        ".note.GNU-stack",
    ];
    let offsets = names.map(|s| name(&mut labels, s));
    let sections = [
        Section {
            kind: 1,
            flags: 6,
            link: 0,
            info: 0,
            align: 16,
            stride: 0,
            data: text,
        },
        Section {
            kind: 4,
            flags: 0x40,
            link: 3,
            info: 1,
            align: 8,
            stride: 24,
            data: &relocations,
        },
        Section {
            kind: 2,
            flags: 0,
            link: 4,
            info: 1,
            align: 8,
            stride: 24,
            data: &symbols,
        },
        Section {
            kind: 3,
            flags: 0,
            link: 0,
            info: 0,
            align: 1,
            stride: 0,
            data: &strings,
        },
        Section {
            kind: 3,
            flags: 0,
            link: 0,
            info: 0,
            align: 1,
            stride: 0,
            data: &labels,
        },
        Section {
            kind: 1,
            flags: 0,
            link: 0,
            info: 0,
            align: 1,
            stride: 0,
            data: &[],
        },
    ];
    let mut out = elf_header(false, 64, false);
    out.resize(64 + 7 * 64, 0);
    for (index, s) in sections.iter().enumerate() {
        let alignment = s.align as usize;
        out.resize(out.len().div_ceil(alignment) * alignment, 0);
        let mut row = vec![];
        row.extend(offsets[index].to_le_bytes());
        row.extend(s.kind.to_le_bytes());
        row.extend(s.flags.to_le_bytes());
        row.extend(0u64.to_le_bytes());
        row.extend((out.len() as u64).to_le_bytes());
        row.extend((s.data.len() as u64).to_le_bytes());
        row.extend(s.link.to_le_bytes());
        row.extend(s.info.to_le_bytes());
        row.extend(s.align.to_le_bytes());
        row.extend(s.stride.to_le_bytes());
        let pos = 64 * (index + 2);
        out[pos..pos + 64].copy_from_slice(&row);
        out.extend(s.data);
    }
    out
}

pub(super) fn c_identifier(name: &str) -> bool {
    // The source lexer already restricts names to ASCII identifiers.
    // Exposed signatures must work in C and C++ translation units.
    const RESERVED:&str="alignas alignof and and_eq asm auto bitand bitor bool break case catch char char8_t char16_t char32_t class compl concept const consteval constexpr constinit const_cast continue co_await co_return co_yield decltype default delete do double dynamic_cast else enum explicit export extern false float for friend goto if inline int int64_t long mutable namespace new noexcept not not_eq nullptr operator or or_eq private protected public register reinterpret_cast requires restrict return short signed sizeof static static_assert static_cast struct switch template this thread_local throw true try typedef typeid typename union unsigned using virtual void volatile wchar_t while xor xor_eq";
    !name.starts_with('_') && !RESERVED.split_ascii_whitespace().any(|s| s == name)
}

pub(super) fn header(unit: &Unit) -> String {
    let mut result = String::from(
        "#pragma once\n#include <stdint.h>\n#ifdef __cplusplus\nextern \"C\" {\n#endif\n",
    );
    for f in &unit.functions {
        if (f.export || f.foreign) && f.name != "main" {
            let ty = if f.result { "int64_t" } else { "void" };
            let params = if f.params == 0 {
                "void".to_owned()
            } else {
                vec!["int64_t"; f.params].join(", ")
            };
            writeln!(result, "{ty} {}({params});", f.name).unwrap();
        }
    }
    result.push_str("#ifdef __cplusplus\n}\n#endif\n");
    result
}

//! Structured scalar instructions shared by the direct encoders. A slot
//! holds a signed 64-bit value. Checked booleans are represented by 0 and 1.
use crate::{ir, Pos, Result, Target};
mod arithmetic;
mod arm64;
mod elf;
mod flat;
pub(crate) mod host;
mod lower;
mod macho;
mod native;
mod opt;
mod specialize;
mod wasm;
mod x86;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// Linux x86-64 ELF (retained for compatibility).
    Native,
    Pe,
    MachO,
    Object,
    Wasm,
}

impl Backend {
    /// Direct executable format for the current compiler host, if supported.
    pub fn local() -> Option<Self> {
        match (std::env::consts::OS, std::env::consts::ARCH) {
            ("linux", "x86_64") => Some(Self::Native),
            ("windows", "x86_64") => Some(Self::Pe),
            ("macos", "aarch64") => Some(Self::MachO),
            _ => None,
        }
    }
}

pub struct Binary {
    pub bytes: Vec<u8>,
    pub header: String,
}

/// An optional trusted, caller-owned, per-function code cache. The compiler
/// still resolves imports and checks types and effects on every build.
pub trait CodeCache {
    fn enabled(&self) -> bool {
        true
    }
    fn read(&mut self, key: &[u8]) -> Option<Vec<u8>>;
    fn write(&mut self, key: &[u8], bytes: &[u8]);
}
impl CodeCache for () {
    fn enabled(&self) -> bool {
        false
    }
    fn read(&mut self, _: &[u8]) -> Option<Vec<u8>> {
        None
    }
    fn write(&mut self, _: &[u8], _: &[u8]) {}
}

type Slot = usize;
type Block = Vec<Step>;

/// Managed values use internal pointers. The checked source language has
/// no operation that turns an integer into a pointer.
#[derive(Debug, Clone, Copy)]
enum Address {
    Literal(usize),
    Arena,
}
#[derive(Debug, Clone, Copy)]
enum Width {
    Byte,
    Word,
}
const LIMIT_MESSAGE: &[u8] = b"krygo: direct memory limit exceeded\n";
#[derive(Debug, Clone)]
enum Step {
    Const(Slot, i64),
    Copy(Slot, Slot),
    Calc(Slot, String, Slot, Slot),
    Call(Option<Slot>, usize, Vec<Slot>),
    Return(Option<Slot>),
    If(Slot, Block, Block),
    // Evaluate each test in order and stop at the first false result.
    Loop(Vec<(Block, Slot)>, Block),
    Select(Slot, Slot, Slot, Slot),
    Check(Slot),
    Capacity(Slot),
    Address(Slot, Address),
    Load(Slot, Slot, Width),
    Store(Slot, Slot, Width),
    Span(Slot, Slot),
    Text(usize, usize),
    Number(Slot),
}

#[derive(Debug, Default)]
struct Func {
    name: String,
    params: usize,
    result: bool,
    export: bool,
    foreign: bool,
    slots: usize,
    body: Block,
}
#[derive(Default)]
struct Unit {
    functions: Vec<Func>,
    entry: Option<usize>,
    text: Vec<u8>,
    numbers: bool,
    console: bool,
    arena: bool,
    arena_size: usize,
    stats: bool,
    wasm: bool,
}
impl Unit {
    fn reservation(&self) -> usize {
        if self.arena {
            self.arena_size
        } else {
            0
        }
    }
    fn header(&self) -> i64 {
        if self.stats {
            24
        } else {
            8
        }
    }
}

pub(crate) fn compile(
    program: &ir::Program,
    target: Target,
    backend: Backend,
    cache: &mut dyn CodeCache,
) -> Result<Binary> {
    let specializations = specialize::instantiate(program, target, backend)?;
    let program = specializations.as_ref().unwrap_or(program);
    let mut unit = lower::lower(program, target, backend)?;
    arithmetic::expand_remainder(&mut unit.functions);
    let reachable = opt::reachable(&unit.functions);
    opt::optimize_calls(&mut unit.functions);
    if unit.arena {
        lower::reclaim(program, &mut unit);
    }
    opt::discard_unused(&mut unit, &reachable);
    let header = if backend == Backend::Object {
        elf::header(&unit)
    } else {
        String::new()
    };
    let bytes = match backend {
        Backend::Wasm => wasm::module(&unit, cache),
        Backend::MachO => arm64::encode(&unit, cache)?,
        Backend::Pe | Backend::Object | Backend::Native => x86::encode(&unit, backend, cache)?,
    };
    Ok(Binary { bytes, header })
}

const WRITE: u32 = u32::MAX;
const NUMBER: u32 = WRITE - 1;
const DATA: u32 = WRITE - 2;
const ARITH: u32 = WRITE - 3;
const ASSERT: u32 = WRITE - 4;
const ARENA: u32 = ASSERT - 1;
const LIMIT: u32 = ASSERT - 2;

// Cache unresolved machine code, never absolute addresses. Every build
// relinks the fragments, including when another function has moved.
#[derive(Default)]
struct Fragment {
    bytes: Vec<u8>,
    refs: Vec<(usize, u32)>,
}
impl Fragment {
    fn pack(&self) -> Vec<u8> {
        let mut out = (self.refs.len() as u32).to_le_bytes().to_vec();
        for &(offset, id) in &self.refs {
            out.extend((offset as u32).to_le_bytes());
            out.extend(id.to_le_bytes());
        }
        out.extend(&self.bytes);
        out
    }
    fn unpack(data: &[u8], count: usize) -> Option<Self> {
        let mut words = data
            .chunks_exact(4)
            .map(|n| u32::from_le_bytes(n.try_into().unwrap()));
        let len = words.next()? as usize;
        let body = data.get(4usize.checked_add(len.checked_mul(8)?)?..)?;
        let mut refs = vec![];
        for _ in 0..len {
            let offset = words.next()? as usize;
            let id = words.next()?;
            if offset.checked_add(4)? > body.len() || (id as usize >= count && id < LIMIT) {
                return None;
            }
            refs.push((offset, id));
        }
        Some(Self {
            bytes: body.to_vec(),
            refs,
        })
    }
}
// Marshal cache requests on the caller thread. Workers only see immutable
// functions, and the linker consumes the fragments in source order.
fn fragments(
    arch: &str,
    functions: &[Func],
    cache: &mut dyn CodeCache,
    generate: fn(&Func) -> Fragment,
) -> Vec<Fragment> {
    let mut output = Vec::with_capacity(functions.len());
    let mut misses = Vec::new();
    for (i, f) in functions.iter().enumerate() {
        if f.foreign {
            output.push(Fragment::default());
            continue;
        }
        let key = cache.enabled().then(|| format!("{arch}:{f:?}"));
        let hit = key
            .as_ref()
            .and_then(|k| cache.read(k.as_bytes()))
            .and_then(|bytes| Fragment::unpack(&bytes, functions.len()));
        output.push(hit.unwrap_or_else(|| {
            misses.push((i, key));
            Fragment::default()
        }));
    }
    let large = misses.len() >= 32
        && misses
            .iter()
            .map(|(i, _)| functions[*i].slots)
            .sum::<usize>()
            >= 2048;
    let workers = if large {
        std::thread::available_parallelism().map_or(1, |n| n.get().min(4))
    } else {
        1
    };
    let mut store = |i: usize, key: &Option<String>, part: Fragment| {
        if let Some(k) = key {
            cache.write(k.as_bytes(), &part.pack());
        }
        output[i] = part;
    };
    if workers == 1 {
        for (i, key) in misses {
            store(i, &key, generate(&functions[i]));
        }
    } else {
        std::thread::scope(|s| {
            let mut pending = Vec::new();
            for chunk in misses.chunks(misses.len().div_ceil(workers)) {
                let work = move || {
                    chunk
                        .iter()
                        .map(|(i, _)| generate(&functions[*i]))
                        .collect::<Vec<_>>()
                };
                match std::thread::Builder::new().spawn_scoped(s, work) {
                    Ok(handle) => pending.push((chunk, handle)),
                    Err(_) => {
                        for (i, key) in chunk {
                            store(*i, key, generate(&functions[*i]));
                        }
                    }
                }
            }
            for (chunk, handle) in pending {
                for ((i, key), part) in chunk.iter().zip(handle.join().expect("encoder failed")) {
                    store(*i, key, part);
                }
            }
        });
    }
    output
}

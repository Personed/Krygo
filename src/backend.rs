//! Structured scalar instructions shared by the direct encoders. A slot
//! holds a signed 64-bit value. Checked booleans are represented by 0 and 1.
use crate::{ir, Pos, Result, Target};
mod elf;
pub(crate) mod host;
mod lower;
mod opt;
mod wasm;
mod x86;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    Native,
    Object,
    Wasm,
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
#[derive(Debug)]
enum Step {
    Const(Slot, i64),
    Copy(Slot, Slot),
    Calc(Slot, String, Slot, Slot),
    Call(Option<Slot>, usize, Vec<Slot>),
    Return(Option<Slot>),
    If(Slot, Block, Block),
    Loop(Block, Slot, Block),
    Check(Slot),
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
}

pub(crate) fn compile(
    program: &ir::Program,
    target: Target,
    backend: Backend,
    cache: &mut dyn CodeCache,
) -> Result<Binary> {
    let mut unit = lower::lower(program, target, backend)?;
    for function in &mut unit.functions {
        opt::optimize(function);
    }
    let header = if backend == Backend::Object {
        elf::header(&unit)
    } else {
        String::new()
    };
    let bytes = match backend {
        Backend::Wasm => wasm::module(&unit, cache),
        Backend::Object | Backend::Native => x86::encode(&unit, backend, cache)?,
    };
    Ok(Binary { bytes, header })
}

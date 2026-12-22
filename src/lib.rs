//! Krygo's front end, Rust bootstrap backend and direct binary encoders.
//! Compiling a source string does not touch disk, spawn a process or run the program.
#![forbid(unsafe_code)]

mod embedded;

macro_rules! source {
    ($name:literal) => {
        crate::embedded::unpack(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/",
            $name,
            ".packed"
        )))
    };
}

mod ast;
mod backend;
pub use backend::{Backend, Binary, CodeCache};
mod check;
mod definition;
pub use definition::{declaration_headers, definition_at, project_symbols, Symbol};
mod emit;
pub use emit::probes::Probes;
mod format;
pub use format::format_source;
mod ir;
mod lex;
mod lint;
pub use lint::lint_package;
mod parse;
mod project;
mod recheck;
pub use recheck::{
    check_incremental, check_package_unchanged, check_unchanged, CheckUpdate, CheckedProgram,
    CompilerSession,
};
mod stdlib;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pos {
    pub file: usize,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub at: Pos,
    pub code: &'static str,
    pub message: String,
}

impl Pos {
    fn error(self, code: &'static str, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            at: self,
            code,
            message: message.into(),
        }
    }
}

impl Diagnostic {
    pub fn render(&self, filename: &str, source: &str) -> String {
        let Pos { line, column, .. } = self.at;
        let content = source
            .split('\n')
            .nth(line.saturating_sub(1))
            .unwrap_or("")
            .trim_end_matches('\r');
        let pad: String = content
            .chars()
            .take(column.saturating_sub(1))
            .map(|c| if c == '\t' { '\t' } else { ' ' })
            .collect();
        let margin = " ".repeat(line.to_string().len());
        format!(
            "{filename}:{line}:{column}  error[{}] {}\n{line} | {content}\n{margin} | {pad}^",
            self.code, self.message
        )
    }
}

type Result<T> = std::result::Result<T, Diagnostic>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Check,
    Application,
    Tests,
}

/// True for a non-keyword that can name a module in an import.
pub fn is_identifier(s: &str) -> bool {
    matches!(s.as_bytes().first(), Some(b'a'..=b'z' | b'A'..=b'Z' | b'_'))
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && !parse::reserved(s)
}

/// Validate the full module. Check mode allows modules without an entry point.
pub fn compile(source: &str, target: Target) -> Result<String> {
    compile_project("", source, target, |_| {
        Err("use compile_project with a module loader".into())
    })
}

/// Compile a module graph. The callback receives a logical module path (`foo::bar`) without
/// an extension. File 0 is the root. Other file IDs follow successful loads.
pub fn compile_project(
    root: &str,
    source: &str,
    target: Target,
    load: impl FnMut(&str) -> std::result::Result<String, String>,
) -> Result<String> {
    compile_package(root, source, target, &[], load)
}

/// Like `compile_project`, with local packages. A declared alias `x`
/// resolves to `x::lib` and its sibling imports stay under `x`.
pub fn compile_package(
    root: &str,
    source: &str,
    target: Target,
    packages: &[String],
    mut load: impl FnMut(&str) -> std::result::Result<String, String>,
) -> Result<String> {
    compile_with_probes(root, source, target, packages, &mut load, None)
}

/// Generate a Rust application or test harness with optional debugging probes.
pub fn compile_with_probes(
    root: &str,
    source: &str,
    target: Target,
    packages: &[String],
    mut load: impl FnMut(&str) -> std::result::Result<String, String>,
    probes: Option<Probes>,
) -> Result<String> {
    let (module, access) = project::collect(root, source, packages, &mut load)?;
    if target == Target::Check {
        check::check_only(&module, access)?;
        return Ok(String::new());
    }
    let sources = emit::runtime_sources(&access);
    let program = check::validate(&module, access, target)?;
    if let Some(f) = program.functions.iter().find(|f| f.foreign.is_some()) {
        return Err(f.at.error(
            "E100",
            "C functions require --target object or --target native with --link",
        ));
    }
    Ok(match probes {
        Some(mode) => emit::probes::generate(program, target, sources, mode),
        None => emit::rust(program, target, sources),
    })
}

/// Check a complete project and emit a binary directly from the typed IR.
/// Application mode requires a main function. Check mode emits library exports.
pub fn compile_binary(
    root: &str,
    source: &str,
    target: Target,
    backend: Backend,
    packages: &[String],
    mut load: impl FnMut(&str) -> std::result::Result<String, String>,
    cache: &mut dyn CodeCache,
) -> Result<Binary> {
    let (module, access) = project::collect(root, source, packages, &mut load)?;
    let program = check::validate(&module, access, target)?;
    backend::compile(&program, target, backend, cache)
}

/// The embedding application can install the executable bytes or compile the C11
/// translation unit using a local GCC or Clang driver.
pub enum NativeOutput {
    Machine(Binary),
    C(String),
}

/// Validate once and select a native generator. The optional direct encoder
/// may decline an unsupported operation, but never suppresses a semantic error.
pub fn compile_native(
    root: &str,
    source: &str,
    target: Target,
    prefer_direct: bool,
    packages: &[String],
    load: impl FnMut(&str) -> std::result::Result<String, String>,
    cache: &mut dyn CodeCache,
) -> Result<NativeOutput> {
    compile_native_report(root, source, target, prefer_direct, packages, load, cache)
        .map(|(output, _)| output)
}

/// Return the first backend restriction if the compiler selected C11.
pub fn compile_native_report(
    root: &str,
    source: &str,
    target: Target,
    prefer_direct: bool,
    packages: &[String],
    mut load: impl FnMut(&str) -> std::result::Result<String, String>,
    cache: &mut dyn CodeCache,
) -> Result<(NativeOutput, Option<Diagnostic>)> {
    let mut reason = None;
    let (module, access) = project::collect(root, source, packages, &mut load)?;
    let target = if target == Target::Tests {
        target
    } else {
        Target::Application
    };
    let program = check::validate(&module, access, target)?;
    if let Some(backend) = Backend::local().filter(|_| prefer_direct) {
        match backend::compile(&program, target, backend, cache) {
            Ok(bin) => return Ok((NativeOutput::Machine(bin), None)),
            Err(d) if d.code == "E101" => reason = Some(d),
            Err(d) => return Err(d),
        }
    }
    backend::host::emit(&program, target).map(|s| (NativeOutput::C(s), reason))
}

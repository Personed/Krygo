//! Krygo's front end and native bootstrap backend.
//! Compiling a source string does not touch disk, spawn a process or run the program.
#![forbid(unsafe_code)]

mod ast;
mod check;
mod emit;
mod ir;
mod lex;
mod parse;
mod project;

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

/// Validate the full module. Check mode allows modules without an entry point.
pub fn compile(source: &str, target: Target) -> Result<String> {
    compile_project("", source, target, |_| {
        Err("use compile_project with a module loader".into())
    })
}

/// Compile a module graph. The callback receives a sibling module name without
/// an extension. File 0 is the root. Other file IDs follow successful loads.
pub fn compile_project(
    root: &str,
    source: &str,
    target: Target,
    mut load: impl FnMut(&str) -> std::result::Result<String, String>,
) -> Result<String> {
    let (module, access) = project::collect(root, source, &mut load)?;
    let program = check::validate(&module, access, target)?;
    match target {
        Target::Check => Ok(String::new()),
        _ => Ok(emit::rust(&program, target)),
    }
}

//! Krygo's front end and native bootstrap backend.
//! Compiling a source string does not touch disk, spawn a process or run the program.
#![forbid(unsafe_code)]

mod ast;
mod check;
mod lex;
mod parse;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pos {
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
        let Pos { line, column } = self.at;
        let content = source
            .split('\n')
            .nth(line - 1)
            .unwrap_or("")
            .trim_end_matches('\r');
        let pad: String = content
            .chars()
            .take(column - 1)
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
    let module = parse::module(lex::tokens(source)?)?;
    check::generate(&module, target)
}

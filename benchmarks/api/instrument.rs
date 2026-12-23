// A rustc stand-in for two separate diagnostic builds. Never used for timings.
use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};
fn main() -> ExitCode {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let app = args
        .iter()
        .map(Path::new)
        .find(|p| p.ends_with("app.rs"))
        .unwrap();
    let code = fs::read_to_string(app).unwrap();
    // Parallel dispatch also increments served, before the worker replies.
    // Use the serial shutdown check after delivery when available (1.3+).
    let shutdown = "if self.reply_buffers.stopping.get() {";
    let line = if code.contains(shutdown) {
        shutdown
    } else {
        "served += 1;"
    };
    assert_eq!(code.matches(line).count(), 1);
    let start = "let mut connection = None;";
    assert_eq!(code.matches(start).count(), 1);
    let code = code
        .replace(start, &format!("meter::reset(); {start}"))
        .replace(
            line,
            &format!(r#"eprintln!("ALLOC {{}}", meter::reset()); {line}"#),
        );
    fs::write(app, code).unwrap();
    let mut library = std::ffi::OsString::from("meter=");
    library.push(env::var_os("KRYGO_METER").unwrap());
    if Command::new("rustc")
        .args(args)
        .arg("--extern")
        .arg(library)
        .status()
        .unwrap()
        .success()
    {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

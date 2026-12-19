#![forbid(unsafe_code)]

use krygo::{compile_project, Target};
use std::env::{self, consts::EXE_SUFFIX};
use std::ffi::OsString;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

const HELP: &str = "\
Krygo — a native programming language with checked effects

  krygo new DIR                     Start a project with main.kg
  krygo check [FILE]                Check syntax, types and effects
  krygo run [FILE] [--record LOG]   Compile and run a program
  krygo replay FILE LOG             Reuse inputs and verify output
  krygo test [FILE]                 Run pure tests across all imports
  krygo build [FILE] [-o PATH]      Build an optimized native program
  krygo --version                   Show the compiler version

FILE defaults to main.kg. Compiling an executable requires rustc on PATH.
Recordings contain readable input and output. Keep private data out of them.";

const STARTER: &str = r#"fn greet(name: String) -> String {
    return "Hello, {name}!"
}

fn main() uses Console {
    print(greet("Krygo"))
}

test "a personal greeting" {
    assert_eq(greet("Ada"), "Hello, Ada!")
}
"#;

type Result<T> = std::result::Result<T, String>;
fn path_error(path: &Path, e: io::Error) -> String {
    format!("{}: {e}", path.display())
}

struct Scratch(PathBuf);
impl Scratch {
    fn create() -> Result<Self> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let name = format!("krygo-{}-{stamp}", std::process::id());
        let dir = env::temp_dir().join(name);
        #[cfg(unix)]
        let created = {
            use std::os::unix::fs::DirBuilderExt;
            DirBuilder::new().mode(0o700).create(&dir)
        };
        #[cfg(not(unix))]
        let created = DirBuilder::new().create(&dir);
        created.map_err(|e| path_error(&dir, e))?;
        Ok(Self(dir))
    }
    fn build(&self, code: &str, release: bool) -> Result<PathBuf> {
        let source = self.0.join("app.rs");
        let bin = self.0.join(format!("app{EXE_SUFFIX}"));
        fs::write(&source, code).map_err(|e| path_error(&source, e))?;
        let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let mut cmd = Command::new(rustc);
        cmd.arg("--edition=2021")
            .arg("-C")
            .arg("overflow-checks=yes");
        if release {
            cmd.arg("-O").arg("-C").arg("strip=symbols");
        }
        let result = cmd
            .arg(&source)
            .arg("-o")
            .arg(&bin)
            .output()
            .map_err(|e| format!("could not start rustc ({e}). Install Rust or set RUSTC"))?;
        if !result.status.success() {
            return Err(format!(
                "native backend failed\n{}",
                String::from_utf8_lossy(&result.stderr)
            ));
        }
        Ok(bin)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// Never replace a source file, prior build or symlink via -o.
fn install(bin: &Path, dest: &Path) -> io::Result<()> {
    let mut src = File::open(bin)?;
    let mut output = OpenOptions::new().write(true).create_new(true).open(dest)?;
    let result = io::copy(&mut src, &mut output)
        .and_then(|_| output.set_permissions(src.metadata()?.permissions()));
    if result.is_err() {
        drop(output);
        let _ = fs::remove_file(dest);
    }
    result
}

fn main() -> ExitCode {
    match run(env::args_os().skip(1).collect()) {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("krygo: {message}");
            ExitCode::from(1)
        }
    }
}

fn run(args: Vec<OsString>) -> Result<u8> {
    let Some((action, rest)) = args.split_first() else {
        println!("{HELP}");
        return Ok(0);
    };
    let cmd = action.to_str().unwrap_or_default();
    let bad_args = || format!("invalid arguments\n\n{HELP}");
    match (cmd, rest) {
        ("--version" | "-V", []) => {
            println!("krygo {}", env!("CARGO_PKG_VERSION"));
            return Ok(0);
        }
        ("--help" | "-h" | "help", []) => {
            println!("{HELP}");
            return Ok(0);
        }
        ("new", [dir]) => {
            let dir = Path::new(dir);
            fs::create_dir(dir).map_err(|e| path_error(dir, e))?;
            let file = dir.join("main.kg");
            fs::write(&file, STARTER).map_err(|e| path_error(&file, e))?;
            fs::write(dir.join(".gitignore"), "*.ktr\n/main\n/main.exe\n")
                .map_err(|e| path_error(dir, e))?;
            println!("created {}", file.display());
            return Ok(0);
        }
        _ => {}
    }
    let mut runtime_args: Vec<&std::ffi::OsStr> = Vec::new();
    let mut output = None;
    let files = match (cmd, rest) {
        ("run", [files @ .., flag, trace]) if flag == "--record" => {
            runtime_args.extend([flag.as_os_str(), trace.as_os_str()]);
            files
        }
        ("replay", [_, trace]) => {
            runtime_args.extend([std::ffi::OsStr::new("--replay"), trace.as_os_str()]);
            &rest[..1]
        }
        ("build", [files @ .., flag, path]) if flag == "-o" => {
            output = Some(PathBuf::from(path));
            files
        }
        ("run" | "check" | "build" | "test", files) => files,
        _ => return Err(bad_args()),
    };
    let file = match files {
        [] => Path::new("main.kg"),
        [p] if !p.to_string_lossy().starts_with('-') => Path::new(p),
        _ => return Err(bad_args()),
    };
    let target = match cmd {
        "check" => Target::Check,
        "test" => Target::Tests,
        _ => Target::Application,
    };
    let src = fs::read_to_string(file).map_err(|e| path_error(file, e))?;
    let mut imports = Vec::new();
    let root = file.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let code = compile_project(root, &src, target, |name| {
        let path = file.with_file_name(format!("{name}.kg"));
        let text = fs::read_to_string(&path).map_err(|e| path_error(&path, e))?;
        imports.push((path, text.clone()));
        Ok(text)
    })
    .map_err(|d| {
        if d.at.file == 0 {
            d.render(&file.to_string_lossy(), &src)
        } else {
            let (path, text) = &imports[d.at.file - 1];
            d.render(&path.to_string_lossy(), text)
        }
    })?;
    if target == Target::Check {
        println!("checked {}", file.display());
        return Ok(0);
    }
    let temp = Scratch::create()?;
    let binary = temp.build(&code, cmd == "build")?;
    if cmd == "build" {
        let dest = match output {
            Some(p) => p,
            None => {
                let mut name = file.file_stem().ok_or_else(bad_args)?.to_owned();
                name.push(EXE_SUFFIX);
                PathBuf::from(name)
            }
        };
        install(&binary, &dest).map_err(|e| path_error(&dest, e))?;
        println!("built {}", dest.display());
        return Ok(0);
    }
    let status = Command::new(&binary)
        .args(runtime_args)
        .status()
        .map_err(|e| path_error(&binary, e))?;
    Ok(status
        .code()
        .and_then(|n| u8::try_from(n).ok())
        .unwrap_or(1))
}

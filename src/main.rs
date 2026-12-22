#![forbid(unsafe_code)]

mod check_server;
mod devtools;
mod direct;
mod embedded;
mod format_cli;
mod incremental;
mod manifest;
mod packages;
mod tools;
mod trace;
use krygo::{compile_with_probes, CodeCache, Probes, Target};
use std::env::{self, consts::EXE_SUFFIX};
use std::ffi::OsString;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

const HELP: &str = "\
Krygo — a native programming language with checked effects

  krygo doctor [--json]             Report platform and available tools
  krygo lint [PATH] [--json]        Check types and flag redundant code
  krygo watch [PATH] [--once] [--interval MS]  Recheck changed sources
  krygo new [--lib] DIR             Create an application or library
  krygo init [DIR]                  Add a manifest to an existing directory
  krygo info [DIR]                  Inspect a local package
  krygo tree [DIR] [--json]         Show dependencies and pinned revisions
  krygo search [TERM] [--registry URL] [--rev REF]
  krygo add NAME [--registry URL] [--rev REF] [--version RANGE]
  krygo add NAME DIR                Register a project-local library
  krygo add NAME --git URL [--rev REF] [--subdir DIR]
  krygo fetch [--locked]            Cache pinned Git sources
  krygo update [NAME]               Resolve new Git revisions
  krygo remove NAME                 Remove its manifest entry
  krygo publish --registry DIR --git URL --description TEXT [--rev REF] [--subdir DIR] [--dry-run|--push]
  krygo outdated [--json]           Compare locked and available commits
  krygo workspace COMMAND [--package NAME] [ARGS]
  krygo doc [PATH]                  Generate .krygo/doc/index.html
  krygo clean [--dry-run]           Remove generated docs and build cache entries
  krygo bench [PATH] [--samples N] [--target BACKEND] [--json] [--report FILE]
  krygo lsp                         Start the language server over stdio
  krygo check [PATH] [--json] [--stdin|--buffers] [--incremental DIR]
  krygo check-server [PATH] [--incremental DIR]  Check or emit Wasm over stdio
  krygo symbols [PATH] [--json] [--stdin|--buffers]  Index project declarations
  krygo definition FILE LINE COLUMN [--stdin|--buffers]  Find a declaration as JSON
  krygo fmt [--check] [PATH]        Format a source or project, or use --stdin
  krygo run [PATH] [OPTIONS]        Compile and run a program
  krygo replay PATH LOG [--target host|rust|native] [--until N] [--step]
  krygo replay PATH LOG --debug [--break N] [--break-at LINE] [--resume FILE] [--diff LOG]
  krygo trace checkpoint LOG --at N -o FILE   Save a validated replay position
  krygo trace inspect LOG [--show-values]   List recorded events
  krygo trace diff LEFT RIGHT       Locate the first differing event
  krygo trace verify LOG            Check trace structure without execution
  krygo trace stats LOG [--json]    Count events, bytes and recorded errors
  krygo trace timeline LOG [--from N] [--limit N] [--json]
  krygo trace export LOG --redacted [-o FILE]   Share a value-free JSON report
  krygo test [PATH] [--coverage FILE]   Run pure tests across all imports
  krygo build [PATH] [--explain-target] [--tls] [--with-replay] [-o FILE]  Build an optimized native program
  krygo build --target object FILE [--header FILE] [-o FILE]
  krygo --version                   Show the compiler version

Build, run and test accept --target rust (default), native, host, elf, pe, macho or wasm
and --incremental DIR. Use --link FILE.o with native on Linux x86-64.
PATH is a file or project directory, defaulting to the current directory.
Run options are --record LOG, --allow-read DIR and --allow-write DIR.
Repeat --allow-env KEY, --allow-net ORIGIN or --allow-listen IP:PORT as needed.
Use --allow-net-get ORIGIN or --allow-net-post ORIGIN to restrict the method.
Pass --tls-cert CHAIN.pem --tls-key KEY.pem to run a TLS server.
File, environment and network access are disabled by default.
Native tries ELF (Linux x64), PE (Windows x64) or Mach-O (macOS ARM64), then host.
Host needs GCC or Clang. Direct elf, pe, macho, object and wasm support scalar code.
Traces contain full payloads.";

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
    fn build(
        &self,
        code: &str,
        release: bool,
        tls: bool,
        incremental: Option<PathBuf>,
        debug: bool,
    ) -> Result<PathBuf> {
        let source = self.0.join("app.rs");
        let bin = self.0.join(format!("app{EXE_SUFFIX}"));
        fs::write(&source, code).map_err(|e| path_error(&source, e))?;
        if tls {
            return self.tls_build(release);
        }
        let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let mut cmd = Command::new(rustc);
        if debug {
            cmd.args(["--cfg", "krygo_debug"]);
        }
        cmd.arg("--edition=2021")
            .arg("-C")
            .arg("overflow-checks=yes");
        if let Some(dir) = incremental {
            let mut arg = OsString::from("incremental=");
            arg.push(dir);
            cmd.arg("-C").arg(arg).arg("--crate-name").arg("krygo_app");
        }
        if release {
            // Checked Krygo failures use explicit diagnostics and exit.
            // Standalone release programs need no panic unwinding tables.
            cmd.args([
                "-C",
                "opt-level=2",
                // This is a standalone binary. Skip rustc's implicit local
                // ThinLTO and the bitcode payload it would otherwise need.
                "-C",
                "lto=off",
                "-C",
                "embed-bitcode=no",
                "-C",
                "panic=abort",
                "-C",
                "strip=symbols",
            ]);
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

    // Compile the generated application with a fixed dependency graph. Keep
    // Cargo manifests out of the user's project and credentials out of builds.
    fn tls_build(&self, release: bool) -> Result<PathBuf> {
        let lock = embedded::unpack(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/Cargo.lock.packed"
        )));
        for (name, contents) in [
            ("Cargo.toml", include_str!("../support/tls/Cargo.toml.in")),
            ("Cargo.lock", lock.as_str()),
        ] {
            let path = self.0.join(name);
            fs::write(&path, contents).map_err(|e| path_error(&path, e))?;
        }
        let target = self.0.join("target");
        let mut cmd = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
        cmd.current_dir(&self.0)
            .args(["build", "--quiet", "--locked", "--target-dir"])
            .arg(&target);
        if release {
            cmd.arg("--release");
        }
        let output = cmd
            .output()
            .map_err(|e| format!("TLS builds require Cargo and a C toolchain: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "TLS backend failed\n{}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        Ok(target
            .join(if release { "release" } else { "debug" })
            .join(format!("app{EXE_SUFFIX}")))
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
    create_output(dest, |output| {
        io::copy(&mut src, output)?;
        output.set_permissions(src.metadata()?.permissions())
    })
}

fn create_output(dest: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let mut output = OpenOptions::new().write(true).create_new(true).open(dest)?;
    let result = write(&mut output);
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

fn bad_args() -> String {
    format!("invalid arguments\n\n{HELP}")
}
fn take_frame<'a>(raw: &mut &'a str) -> Result<&'a str> {
    let (len, contents) = raw.split_once(':').ok_or_else(bad_args)?;
    let n = len.parse::<usize>().map_err(|_| bad_args())?;
    *raw = contents.get(n..).ok_or_else(bad_args)?;
    Ok(&contents[..n])
}
fn run(args: Vec<OsString>) -> Result<u8> {
    let Some((action, rest)) = args.split_first() else {
        println!("{HELP}");
        return Ok(0);
    };
    let cmd = action.to_str().unwrap_or_default();
    match (cmd, rest) {
        ("--version" | "-V", []) => {
            println!("krygo {}", env!("CARGO_PKG_VERSION"));
            return Ok(0);
        }
        ("--help" | "-h" | "help", []) => {
            println!("{HELP}");
            return Ok(0);
        }
        ("doctor", args) => return devtools::doctor(args),
        ("watch", args) => return devtools::watch(args),
        ("lint", args) => return devtools::lint(args),
        ("check-server", args) => return check_server::run(args),
        ("trace", args) => return trace::run(args),
        ("fmt", args) => return format_cli::run(args),
        ("workspace" | "bench" | "publish" | "outdated" | "doc" | "clean" | "lsp", args) => {
            return tools::run(cmd, args)
        }
        ("new", [dir]) if !dir.to_string_lossy().starts_with('-') => {
            manifest::init(Path::new(dir), true, false)?;
            return Ok(0);
        }
        ("new", [flag, dir]) if flag == "--lib" => {
            manifest::init(Path::new(dir), true, true)?;
            return Ok(0);
        }
        ("init" | "info", args) if args.len() <= 1 => {
            let dir = args.first().map_or(Path::new("."), Path::new);
            if cmd == "init" {
                manifest::init(dir, false, false)?
            } else {
                manifest::Project::open(dir)?.info()?
            }
            return Ok(0);
        }
        ("add", [name, flag, url, options @ ..]) if flag == "--git" => {
            let mut rev = None;
            let mut sub = None;
            for pair in options.chunks(2) {
                let [key, value] = pair else {
                    return Err(bad_args());
                };
                let value = value.to_str().ok_or_else(bad_args)?;
                match key.to_str() {
                    Some("--rev") if rev.is_none() => rev = Some(value),
                    Some("--subdir") if sub.is_none() => sub = Some(value),
                    _ => return Err(bad_args()),
                }
            }
            let mut source = format!(
                "git+{}#{}",
                url.to_str().ok_or_else(bad_args)?,
                rev.unwrap_or("HEAD")
            );
            if let Some(dir) = sub {
                source.push(':');
                source.push_str(dir)
            }
            manifest::change(name.to_str().ok_or_else(bad_args)?, Some(&source))?;
            return Ok(0);
        }
        ("tree", args) => {
            let mut directory = None;
            let mut json = false;
            for arg in args {
                if arg == "--json" && !json {
                    json = true;
                } else if !arg.to_string_lossy().starts_with('-') && directory.is_none() {
                    directory = Some(Path::new(arg));
                } else {
                    return Err(bad_args());
                }
            }
            manifest::Project::open(directory.unwrap_or(Path::new(".")))?.tree(json)?;
            return Ok(0);
        }
        ("search", args) => {
            packages::registry::command(false, args)?;
            return Ok(0);
        }
        ("add", args)
            if args.len() == 1
                || args
                    .get(1)
                    .is_some_and(|s| s.to_string_lossy().starts_with("--")) =>
        {
            packages::registry::command(true, args)?;
            return Ok(0);
        }
        ("fetch", []) => {
            packages::sync(false, false, None)?;
            return Ok(0);
        }
        ("fetch", [flag]) if flag == "--locked" => {
            packages::sync(true, false, None)?;
            return Ok(0);
        }
        ("update", args) if args.len() <= 1 => {
            let name = args
                .first()
                .map(|a| a.to_str().ok_or_else(bad_args))
                .transpose()?;
            packages::sync(false, true, name)?;
            return Ok(0);
        }
        ("add", [name, dir]) => {
            manifest::change(
                name.to_str().ok_or_else(bad_args)?,
                Some(dir.to_str().ok_or_else(bad_args)?),
            )?;
            return Ok(0);
        }
        ("remove", [name]) => {
            manifest::change(name.to_str().ok_or_else(bad_args)?, None)?;
            return Ok(0);
        }
        _ => {}
    }
    let mut opts = direct::Options::default();
    let mut coverage = None;
    let mut debug = false;
    let mut protocol = false;
    let mut stops = Vec::new();
    let mut cursor = None;
    let mut explain = false;
    let mut restriction = None;
    let mut runtime_args: Vec<&std::ffi::OsStr> = Vec::new();
    let mut output = None;
    let mut input = None;
    let mut tls = false;
    let mut cert = false;
    let mut key = false;
    let mut json = false;
    let mut stdin = false;
    let mut buffers = false;
    if cmd == "definition" {
        let [file, line, column, flags @ ..] = rest else {
            return Err(bad_args());
        };
        stdin = match flags {
            [] => false,
            [flag] if flag == "--stdin" => true,
            [flag] if flag == "--buffers" => {
                buffers = true;
                true
            }
            _ => return Err(bad_args()),
        };
        let number = |n: &OsString| {
            n.to_str()
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|v| *v > 0)
                .ok_or_else(bad_args)
        };
        cursor = Some((number(line)?, number(column)?));
        input = Some(Path::new(file));
    } else if cmd == "replay" {
        let [path, trace, options @ ..] = rest else {
            return Err(bad_args());
        };
        input = Some(Path::new(path));
        runtime_args.extend([std::ffi::OsStr::new("--replay"), trace.as_os_str()]);
        let mut step = false;
        let mut until = false;
        let mut options = options.iter();
        while let Some(flag) = options.next() {
            match flag.to_str() {
                Some("--target") if opts.target.is_none() => {
                    let value = options
                        .next()
                        .and_then(|v| v.to_str())
                        .ok_or_else(bad_args)?;
                    opts.target = Some(value.to_owned());
                }
                Some("--until") if !until => {
                    let value = options.next().ok_or_else(bad_args)?;
                    trace::positive(value, "--until")?;
                    runtime_args.extend([flag.as_os_str(), value.as_os_str()]);
                    until = true;
                }
                Some("--step") if !step => step = true,
                Some("--debug") if !debug => debug = true,
                Some("--protocol") if !protocol => protocol = true,
                Some("--break") => stops.push(
                    trace::positive(options.next().ok_or_else(bad_args)?, "--break")?.to_string(),
                ),
                Some("--break-at") => {
                    let loc = options
                        .next()
                        .and_then(|v| v.to_str())
                        .ok_or_else(bad_args)?;
                    let parts: Vec<_> = loc.split(':').collect();
                    let (file, line, col) = match parts.as_slice() {
                        [n] => ("0", *n, None),
                        [file, n] => (*file, *n, None),
                        [file, n, col] => (*file, *n, Some(*col)),
                        _ => return Err(bad_args()),
                    };
                    let file = file.parse::<usize>().map_err(|_| bad_args())?;
                    let line = trace::positive(line.as_ref(), "--break-at")?;
                    let mut key = format!("@{file}:{line}");
                    if let Some(col) = col {
                        key.push_str(&format!(
                            ":{}",
                            trace::positive(col.as_ref(), "--break-at")?
                        ))
                    }
                    stops.push(key);
                }
                Some("--resume") => stops
                    .push(trace::resume(trace, options.next().ok_or_else(bad_args)?)?.to_string()),
                Some("--diff") => stops.push(
                    trace::first_difference(trace, options.next().ok_or_else(bad_args)?)?
                        .to_string(),
                ),
                _ => return Err(bad_args()),
            }
        }
        debug |= !stops.is_empty() || protocol;
        if debug && step {
            return Err("use --debug or --step separately".into());
        }
        if step {
            runtime_args.push(std::ffi::OsStr::new("--step"));
        }
    } else if matches!(cmd, "check" | "symbols" | "run" | "test" | "build") {
        let mut iter = rest.iter();
        while let Some(arg) = iter.next() {
            match (cmd, arg.to_str().unwrap_or_default()) {
                (
                    "run",
                    "--allow-read" | "--allow-write" | "--allow-net" | "--allow-net-get"
                    | "--allow-net-post" | "--allow-listen" | "--allow-env" | "--record",
                ) => {
                    let value = iter.next().ok_or_else(bad_args)?;
                    runtime_args.extend([arg.as_os_str(), value.as_os_str()]);
                }
                ("build" | "run" | "test", "--target") if opts.target.is_none() => {
                    opts.target = Some(
                        iter.next()
                            .and_then(|s| s.to_str())
                            .ok_or_else(bad_args)?
                            .to_owned(),
                    );
                }
                ("check" | "build" | "run" | "test", "--incremental")
                    if opts.incremental.is_none() =>
                {
                    opts.incremental = Some(PathBuf::from(iter.next().ok_or_else(bad_args)?));
                }
                ("build" | "run", "--link") => opts
                    .link
                    .push(PathBuf::from(iter.next().ok_or_else(bad_args)?)),
                ("build", "--header") if opts.header.is_none() => {
                    opts.header = Some(PathBuf::from(iter.next().ok_or_else(bad_args)?))
                }
                ("test", "--coverage") if coverage.is_none() => {
                    coverage = Some(iter.next().ok_or_else(bad_args)?)
                }
                ("build", "--explain-target") if !explain => explain = true,
                ("build", "--tls") if !tls => tls = true,
                ("build", "--with-replay") if !opts.with_replay => opts.with_replay = true,
                ("run", flag @ ("--tls-cert" | "--tls-key")) => {
                    let slot = if flag == "--tls-cert" {
                        &mut cert
                    } else {
                        &mut key
                    };
                    if *slot {
                        return Err(bad_args());
                    }
                    *slot = true;
                    let value = iter.next().ok_or_else(bad_args)?;
                    runtime_args.extend([arg.as_os_str(), value.as_os_str()]);
                }
                ("check" | "symbols", "--json") if !json => json = true,
                ("check" | "symbols", "--stdin") if !stdin => stdin = true,
                ("check" | "symbols", "--buffers") if !stdin => {
                    stdin = true;
                    buffers = true
                }
                ("build", "-o") if output.is_none() => {
                    output = Some(PathBuf::from(iter.next().ok_or_else(bad_args)?))
                }
                (_, s) if !s.starts_with('-') && input.is_none() => input = Some(Path::new(arg)),
                _ => return Err(bad_args()),
            }
        }
    } else {
        return Err(bad_args());
    }
    if cert != key {
        return Err("provide both --tls-cert and --tls-key".into());
    }
    let backend = opts.backend(cmd, tls || cert, &runtime_args)?;
    let probes = if debug {
        Some(Probes::Replay)
    } else {
        coverage.map(|_| Probes::Coverage)
    };
    if probes.is_some() && !matches!(backend, direct::Plan::Rust) {
        return Err("debugging and coverage require --target rust".into());
    }
    let project = manifest::Project::open(input.unwrap_or(Path::new("")))?;
    let file = &project.entry;
    let target = match cmd {
        "check" => Target::Check,
        "build" if matches!(opts.target.as_deref(), Some("object" | "wasm")) => Target::Check,
        "test" => Target::Tests,
        _ => Target::Application,
    };
    let mut overlays = std::collections::HashMap::new();
    let src = if buffers {
        // The first frame is the entry. Never resolve a path from an
        // overlay. Only replace contents after ordinary import validation.
        let input = format_cli::stdin()?;
        let mut raw = input.as_str();
        let root = take_frame(&mut raw)?.to_owned();
        while !raw.is_empty() {
            let path = PathBuf::from(take_frame(&mut raw)?);
            if !path.is_absolute()
                || overlays
                    .insert(path, take_frame(&mut raw)?.to_owned())
                    .is_some()
            {
                return Err(bad_args());
            }
        }
        root
    } else if stdin {
        format_cli::stdin()?
    } else {
        fs::read_to_string(file).map_err(|e| path_error(file, e))?
    };
    let packages = project.packages();
    let mut cache = incremental::Cache::open(opts.incremental.as_deref(), cmd == "check")?;
    let mut imports: Vec<(PathBuf, String)> = Vec::new();
    let mut names = vec![];
    let failures = if cmd == "check" && json && cache.enabled() && overlays.is_empty() {
        let key = format!("diagnostic-2 {file:?} {packages:?}");
        if let Some(output) = cache.diagnostic(key.as_bytes(), &project, &src) {
            eprintln!("incremental check: reused diagnostic");
            println!("{output}");
            return Ok(1);
        }
        Some(key)
    } else {
        None
    };
    let root = file.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let mut read = |id: Option<usize>, name: &str| {
        if let Some(id) = id {
            if names.get(id - 1).is_some_and(|old| old == name) {
                if let Some((_, text)) = imports.get(id - 1) {
                    return Ok(text.clone());
                }
            }
            imports.truncate(id - 1);
            names.truncate(id - 1);
            names.push(name.to_owned());
        }
        let path = project.module(name)?;
        let text = if let Some(s) = overlays.get(&path) {
            s.clone()
        } else {
            fs::read_to_string(&path).map_err(|e| path_error(&path, e))?
        };
        // Non-incremental JSON requests only need the source path to
        // identify a diagnostic. Do not retain duplicate module buffers.
        imports.push((
            path,
            if json && id.is_none() {
                String::new()
            } else {
                text.clone()
            },
        ));
        Ok(text)
    };
    let load = |name: &str| read(None, name);
    if cmd == "symbols" {
        let symbols = krygo::project_symbols(root, &src, &packages, load)
            .map_err(|d| format!("{}: {}", d.code, d.message))?;
        use std::fmt::Write;
        let mut quoted_paths = Vec::new();
        let mut output = String::new();
        if json {
            quoted_paths.push(json_string(&file.to_string_lossy()));
            quoted_paths.extend(
                imports
                    .iter()
                    .map(|(path, _)| json_string(&path.to_string_lossy())),
            );
            // Batch symbol records without retaining the entire index as JSON.
            output.reserve(16384);
            output.push('[');
        }
        for (i, s) in symbols.iter().enumerate() {
            let pos = s.at;
            let path = if pos.file == 0 {
                file
            } else {
                &imports[pos.file - 1].0
            };
            if json {
                write!(
                    output,
                    "{}{{\"file\":{},\"line\":{},\"column\":{},\"kind\":\"{}\",\"name\":",
                    if i == 0 { "" } else { "," },
                    quoted_paths[pos.file],
                    pos.line,
                    pos.column,
                    s.kind
                )
                .unwrap();
                append_json_string(&mut output, &s.name);
                output.push_str(if s.public {
                    ",\"public\":true}"
                } else {
                    ",\"public\":false}"
                });
                if output.len() >= 8192 {
                    print!("{output}");
                    output.clear();
                }
            } else {
                println!(
                    "{}:{}:{} {}{} {}",
                    path.display(),
                    pos.line,
                    pos.column,
                    if s.public { "pub " } else { "" },
                    s.kind,
                    s.name
                );
            }
        }
        if json {
            println!("{output}]");
        }
        return Ok(0);
    }
    if let Some((line, column)) = cursor {
        let result = krygo::definition_at(root, &src, &packages, line, column, load)
            .map_err(|d| format!("{}: {}", d.code, d.message))?;
        if let Some(pos) = result {
            let path = if pos.file == 0 {
                file
            } else {
                &imports[pos.file - 1].0
            };
            println!(
                "{{\"file\":{},\"line\":{},\"column\":{}}}",
                json_string(&path.to_string_lossy()),
                pos.line,
                pos.column
            );
        } else {
            println!("null");
        }
        return Ok(0);
    }
    let code = if cmd == "check" && cache.enabled() {
        let key = format!("check-7 {file:?} {packages:?}");
        let previous = cache.check_record(key.as_bytes(), |prefix| {
            krygo::check_package_unchanged(root, &src, &packages, prefix, |id, name| {
                read(Some(id), name)
            })
        });
        if previous.as_ref().is_some_and(Vec::is_empty) {
            cache.save_check(key.as_bytes(), krygo::CheckUpdate::Reused)?;
            return checked(file, json);
        }
        match krygo::check_incremental(
            root,
            &src,
            &packages,
            |id, name| read(Some(id), name),
            previous.as_deref(),
        ) {
            Ok(update) => {
                cache.save_check(key.as_bytes(), update)?;
                return checked(file, json);
            }
            Err(d) => Err(d),
        }
    } else {
        match backend {
            direct::Plan::Direct(b) => {
                krygo::compile_binary(root, &src, target, b, &packages, load, &mut cache)
                    .map(krygo::NativeOutput::Machine)
                    .map(direct::Output::Native)
            }
            direct::Plan::Native(direct) => krygo::compile_native_report(
                root, &src, target, direct, &packages, load, &mut cache,
            )
            .map(|(output, reason)| {
                restriction = reason;
                direct::Output::Native(output)
            }),
            direct::Plan::Rust => compile_with_probes(root, &src, target, &packages, load, probes)
                .map(direct::Output::Rust),
        }
    };
    let code = match code {
        Ok(code) => code,
        Err(d) => {
            let (path, text) = if d.at.file == 0 {
                (file, &src)
            } else {
                let (p, t) = &imports[d.at.file - 1];
                (p, t)
            };
            if json {
                let output = diagnostic_json(path, &d);
                if let Some(key) =
                    failures.filter(|_| d.code != "E080" && names.len() == imports.len())
                {
                    cache.remember(key.as_bytes(), file, &src, names, &imports, &output);
                }
                println!("{output}");
                return Ok(1);
            }
            return Err(d.render(&path.to_string_lossy(), text));
        }
    };
    if explain {
        let reason = match &code {
            direct::Output::Rust(_) if tls => "Rust with Cargo for TLS".to_owned(),
            direct::Output::Rust(_) => "Rust (default compiler toolchain)".to_owned(),
            direct::Output::Native(krygo::NativeOutput::Machine(_)) if !opts.link.is_empty() => {
                "ELF object plus C linker (--link)".to_owned()
            }
            direct::Output::Native(krygo::NativeOutput::Machine(_)) => {
                let kind = match opts.target.as_deref() {
                    Some("native") => match krygo::Backend::local() {
                        Some(krygo::Backend::Pe) => "pe",
                        Some(krygo::Backend::MachO) => "macho",
                        _ => "elf",
                    },
                    Some(name) => name,
                    None => unreachable!(),
                };
                format!("direct {kind}, no external compiler")
            }
            direct::Output::Native(krygo::NativeOutput::C(_)) => {
                if let Some(d) = restriction {
                    let path = if d.at.file == 0 {
                        file
                    } else {
                        &imports[d.at.file - 1].0
                    };
                    format!(
                        "C11 fallback at {}:{}:{} [{}] {}",
                        path.display(),
                        d.at.line,
                        d.at.column,
                        d.code,
                        d.message
                    )
                } else if opts.with_replay {
                    "C11 for replay".to_string()
                } else if opts.target.as_deref() == Some("host") {
                    "C11 requested by --target host".to_string()
                } else {
                    "C11 for this host architecture".to_string()
                }
            }
        };
        eprintln!("target: {reason}");
    }
    let code = match code {
        direct::Output::Rust(code) => code,
        direct::Output::Native(binary) => {
            return opts.finish(cmd, file, output, binary, &runtime_args, cache);
        }
    };
    if target == Target::Check {
        return checked(file, json);
    }
    let temp = Scratch::create()?;
    let binary = temp.build(&code, cmd == "build", tls || cert, cache.rust_dir(), debug)?;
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
    let mut app = Command::new(&binary);
    if probes.is_some() {
        for (id, path) in std::iter::once(file)
            .chain(imports.iter().map(|(p, _)| p))
            .enumerate()
        {
            let path = path.canonicalize().map_err(|e| path_error(path, e))?;
            app.env(format!("KRYGO_FILE_{id}"), path);
        }
        if let Some(dest) = coverage {
            app.env("KRYGO_COVERAGE_PATH", dest);
        }
        if debug {
            app.env("KRYGO_STOPS", stops.join(" "))
                .env_remove("KRYGO_PROTOCOL");
            if protocol {
                app.env("KRYGO_PROTOCOL", "1");
            }
        }
    }
    let status = app
        .args(runtime_args)
        .status()
        .map_err(|e| path_error(&binary, e))?;
    Ok(status
        .code()
        .and_then(|n| u8::try_from(n).ok())
        .unwrap_or(1))
}

fn checked(file: &Path, json: bool) -> Result<u8> {
    if json {
        println!("{{\"ok\":true}}")
    } else {
        println!("checked {}", file.display())
    }
    Ok(0)
}

fn diagnostic_json(path: &Path, d: &krygo::Diagnostic) -> String {
    format!(
        "{{\"ok\":false,\"file\":{},\"line\":{},\"column\":{},\"code\":\"{}\",\"message\":{}}}",
        json_string(&path.to_string_lossy()),
        d.at.line,
        d.at.column,
        d.code,
        json_string(&d.message)
    )
}

fn json_string(value: &str) -> String {
    let mut s = String::with_capacity(value.len() + 2);
    append_json_string(&mut s, value);
    s
}

fn append_json_string(s: &mut String, value: &str) {
    use std::fmt::Write;
    s.push('"');
    for c in value.chars() {
        match c {
            '"' | '\\' => {
                s.push('\\');
                s.push(c)
            }
            c if c < ' ' => write!(s, "\\u{:04x}", c as u32).unwrap(),
            c => s.push(c),
        }
    }
    s.push('"');
}

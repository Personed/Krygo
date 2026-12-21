//! CLI boundary for native executables, direct encoders and explicit C links.
use super::{env, fs, install, path_error, Command, Path, PathBuf, Result, Scratch};
use krygo::{Backend, Binary};
use krygo::{CodeCache, NativeOutput};
use std::ffi::OsStr;
use std::io::Write;

#[derive(Default)]
pub struct Options {
    pub target: Option<String>,
    pub with_replay: bool,
    pub link: Vec<PathBuf>,
    pub header: Option<PathBuf>,
    pub incremental: Option<PathBuf>,
}
pub enum Output {
    Rust(String),
    Native(NativeOutput),
}
pub enum Plan {
    Rust,
    Direct(Backend),
    Native(bool),
}
impl Options {
    pub fn backend(&self, cmd: &str, tls: bool, args: &[&OsStr]) -> Result<Plan> {
        let target = self.target.as_deref().unwrap_or("rust");
        if !self.link.is_empty() && target != "native" {
            return Err("--link requires --target native".into());
        }
        if self.header.is_some() && target != "object" {
            return Err("--header requires --target object".into());
        }
        if tls && self.incremental.is_some() {
            return Err("--tls and --incremental cannot be combined".into());
        }
        if self.with_replay && (!matches!(target, "native" | "host") || !self.link.is_empty()) {
            return Err("--with-replay needs --target host or native without --link".into());
        }
        if target == "rust" {
            return Ok(Plan::Rust);
        }
        let local = matches!(target, "native" | "host") && self.link.is_empty();
        if tls
            || !args.is_empty()
                && (!local
                    || args.chunks(2).any(|pair| {
                        // The CLI appends the standalone replay switch last.
                        if pair.len() == 1 {
                            return cmd != "replay" || pair[0] != "--step";
                        }
                        !matches!(
                            pair[0].to_str(),
                            Some(
                                "--allow-read"
                                    | "--allow-write"
                                    | "--replay"
                                    | "--record"
                                    | "--until"
                            )
                        )
                    }))
        {
            return Err("TLS, environment and network grants require --target rust. Traces and file grants require rust, native or host".into());
        }
        let linux = cfg!(all(target_os = "linux", target_arch = "x86_64"));
        match target {
            "native" if self.link.is_empty() => {
                Ok(Plan::Native(args.is_empty() && !self.with_replay))
            }
            "native" if linux => Ok(Plan::Direct(Backend::Object)),
            "native" => Err("--link requires Linux x86-64".into()),
            "host" => Ok(Plan::Native(false)),
            "elf" if cmd == "build" || linux => Ok(Plan::Direct(Backend::Native)),
            "elf" => Err("running an ELF requires Linux x86-64".into()),
            "pe" if cmd == "build" || Backend::local() == Some(Backend::Pe) => {
                Ok(Plan::Direct(Backend::Pe))
            }
            "pe" => Err("running a PE requires Windows x86-64".into()),
            "macho" if cmd == "build" || Backend::local() == Some(Backend::MachO) => {
                Ok(Plan::Direct(Backend::MachO))
            }
            "macho" => Err("running a Mach-O requires macOS ARM64".into()),
            "object" if cmd == "build" => Ok(Plan::Direct(Backend::Object)),
            "object" => Err("object output requires krygo build".into()),
            "wasm" => Ok(Plan::Direct(Backend::Wasm)),
            _ => Err("expected --target rust, native, host, elf, pe, macho, object or wasm".into()),
        }
    }
    pub fn finish(
        &self,
        cmd: &str,
        file: &Path,
        output: Option<PathBuf>,
        binary: NativeOutput,
        args: &[&OsStr],
        mut cache: super::incremental::Cache,
    ) -> Result<u8> {
        let wasm = self.target.as_deref() == Some("wasm");
        let object = self.target.as_deref() == Some("object");
        let mut scratch = None;
        let Binary {
            bytes,
            header: header_text,
        } = match binary {
            NativeOutput::Machine(binary) => binary,
            NativeOutput::C(source) => Binary {
                bytes: compile_c(
                    scratch.insert(Scratch::create()?),
                    &source,
                    cmd == "build",
                    self.with_replay
                        || args
                            .chunks_exact(2)
                            .any(|p| matches!(p[0].to_str(), Some("--record" | "--replay"))),
                    &mut cache,
                )?,
                header: String::new(),
            },
        };
        cache.finish()?;
        let destination = || {
            output.unwrap_or_else(|| {
                let mut base = file.file_stem().unwrap_or_default().to_owned();
                base.push(if wasm {
                    ".wasm"
                } else if object {
                    ".o"
                } else if self.target.as_deref() == Some("pe") {
                    ".exe"
                } else if self.target.as_deref() == Some("macho") {
                    ".macho"
                } else if self.target.as_deref() == Some("elf") || cfg!(target_os = "linux") {
                    ".elf"
                } else {
                    env::consts::EXE_SUFFIX
                });
                PathBuf::from(base)
            })
        };
        // The encoder already owns the complete image. Only execution or
        // an external link needs a temporary file on the build host.
        if cmd == "build" && self.link.is_empty() {
            let dest = destination();
            if let Some(header) = &self.header {
                if *header == dest || header.try_exists().map_err(|e| path_error(header, e))? {
                    return Err("choose a new, separate header path".into());
                }
            }
            super::create_output(&dest, |file| {
                file.write_all(&bytes)?;
                #[cfg(unix)]
                if !wasm && !object {
                    use std::os::unix::fs::PermissionsExt;
                    file.set_permissions(fs::Permissions::from_mode(0o755))?;
                }
                Ok(())
            })
            .map_err(|e| path_error(&dest, e))?;
            if let Some(path) = &self.header {
                if let Err(e) =
                    super::create_output(path, |file| file.write_all(header_text.as_bytes()))
                {
                    let _ = fs::remove_file(&dest);
                    return Err(path_error(path, e));
                }
            }
            println!("built {}", dest.display());
            return Ok(0);
        }
        let temp = match scratch {
            Some(dir) => dir,
            None => Scratch::create()?,
        };
        let code = temp.0.join(format!("unit{}", env::consts::EXE_SUFFIX));
        fs::write(&code, bytes).map_err(|e| path_error(&code, e))?;
        let program = if self.link.is_empty() {
            #[cfg(unix)]
            if !wasm && !object {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&code, fs::Permissions::from_mode(0o755))
                    .map_err(|e| path_error(&code, e))?;
            }
            code
        } else {
            let obj = temp.0.join("unit.o");
            fs::rename(code, &obj).map_err(|e| path_error(&obj, e))?;
            let app = temp.0.join("app");
            let mut cc = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()));
            cc.arg("-o").arg(&app).arg(obj);
            for lib in &self.link {
                if !lib.is_file()
                    || !matches!(lib.extension().and_then(|s| s.to_str()), Some("o" | "a"))
                {
                    return Err("--link expects a trusted .o or .a file".into());
                }
                cc.arg(lib.canonicalize().map_err(|e| path_error(lib, e))?);
            }
            let linked = cc
                .output()
                .map_err(|e| format!("cannot start C linker: {e}"))?;
            if !linked.status.success() {
                return Err(format!(
                    "C link failed\n{}",
                    String::from_utf8_lossy(&linked.stderr)
                ));
            }
            app
        };
        if cmd == "build" {
            let dest = destination();
            install(&program, &dest).map_err(|e| path_error(&dest, e))?;
            println!("built {}", dest.display());
            return Ok(0);
        }
        let status = if wasm {
            let runner = temp.0.join("run.cjs");
            fs::write(&runner, include_str!("../support/wasm/run.cjs"))
                .map_err(|e| path_error(&runner, e))?;
            Command::new("node")
                .arg(runner)
                .arg(program)
                .status()
                .map_err(|e| format!("running WebAssembly requires Node.js: {e}"))?
        } else {
            Command::new(&program)
                .args(args)
                .status()
                .map_err(|e| path_error(&program, e))?
        };
        Ok(status
            .code()
            .and_then(|n| u8::try_from(n).ok())
            .unwrap_or(1))
    }
}

// A host build is one translation unit. Cache its final linked image as a
// whole so a new runtime, compiler driver or optimization mode invalidates it.
fn compile_c(
    temp: &Scratch,
    source: &str,
    optimized: bool,
    with_replay: bool,
    cache: &mut dyn CodeCache,
) -> Result<Vec<u8>> {
    let cc = env::var_os("CC").unwrap_or_else(|| {
        if cfg!(windows) {
            "gcc".into()
        } else {
            "cc".into()
        }
    });
    let mut flags = vec![
        // Let the driver pipe intermediate assembly directly to the assembler.
        "-pipe",
        "-std=c11",
        if optimized { "-O2" } else { "-O1" },
        "-ffp-contract=off",
    ];
    if with_replay {
        // Included in the cache key along with the generated source.
        flags.push("-DKG_TRACE");
    }
    if optimized {
        // Drop local symbols at link time without changing code optimization.
        if cfg!(target_os = "macos") {
            flags.push("-Wl,-x");
        } else if cfg!(any(target_os = "linux", windows)) {
            flags.push("-s");
        }
    }
    let missing = |e| {
        format!("cannot start {cc:?} ({e}). Install GCC or Clang and set CC to the driver path")
    };
    let key = if cache.enabled() {
        let version = Command::new(&cc)
            .arg("--version")
            .output()
            .map_err(missing)?;
        let mut key = format!("host1:{cc:?}:{flags:?}:").into_bytes();
        key.extend(version.stdout);
        key.extend(source.as_bytes());
        if let Some(bin) = cache.read(&key) {
            return Ok(bin);
        }
        Some(key)
    } else {
        None
    };
    let unit = temp.0.join("program.c");
    let app = temp.0.join(format!("program{}", env::consts::EXE_SUFFIX));
    fs::write(&unit, source).map_err(|e| path_error(&unit, e))?;
    let result = Command::new(&cc)
        .args(flags)
        .arg(unit)
        .arg("-o")
        .arg(&app)
        .arg("-lm")
        .output()
        .map_err(missing)?;
    if !result.status.success() {
        return Err(format!(
            "host compilation failed\n{}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    let bin = fs::read(&app).map_err(|e| path_error(&app, e))?;
    if let Some(key) = key {
        cache.write(&key, &bin);
    }
    Ok(bin)
}

//! CLI boundary for binary targets. Only an explicit --link invokes a
//! system linker. Plain ELF and Wasm builds need no external process.
use super::{env, fs, install, path_error, Command, Path, PathBuf, Result, Scratch};
use krygo::{Backend, Binary};

#[derive(Default)]
pub struct Options {
    pub target: Option<String>,
    pub link: Vec<PathBuf>,
    pub header: Option<PathBuf>,
    pub incremental: Option<PathBuf>,
}
pub enum Output {
    Rust(String),
    Direct(Binary),
}
impl Options {
    pub fn backend(&self, cmd: &str, tls: bool, runtime: bool) -> Result<Option<Backend>> {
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
        if target == "rust" {
            return Ok(None);
        }
        if tls || runtime {
            return Err("TLS, recording and runtime grants require the Rust backend".into());
        }
        match target {
            "native" => {
                if (cmd != "build" || !self.link.is_empty())
                    && !cfg!(all(target_os = "linux", target_arch = "x86_64"))
                {
                    return Err("running or linking a native program requires Linux x86-64".into());
                }
                Ok(Some(if self.link.is_empty() {
                    Backend::Native
                } else {
                    Backend::Object
                }))
            }
            "object" if cmd == "build" => Ok(Some(Backend::Object)),
            "object" => Err("object output requires krygo build".into()),
            "wasm" => Ok(Some(Backend::Wasm)),
            _ => Err("expected --target rust, native, object or wasm".into()),
        }
    }
    pub fn finish(
        &self,
        cmd: &str,
        file: &Path,
        output: Option<PathBuf>,
        binary: Binary,
    ) -> Result<u8> {
        let temp = Scratch::create()?;
        let wasm = self.target.as_deref() == Some("wasm");
        let object = self.target.as_deref() == Some("object");
        let code = temp.0.join("unit");
        fs::write(&code, binary.bytes).map_err(|e| path_error(&code, e))?;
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
            let dest = output.unwrap_or_else(|| {
                let mut base = file.file_stem().unwrap_or_default().to_owned();
                base.push(if wasm {
                    ".wasm"
                } else if object {
                    ".o"
                } else {
                    ".elf"
                });
                PathBuf::from(base)
            });
            if let Some(header) = &self.header {
                if *header == dest || header.try_exists().map_err(|e| path_error(header, e))? {
                    return Err("choose a new, separate header path".into());
                }
            }
            install(&program, &dest).map_err(|e| path_error(&dest, e))?;
            if let Some(path) = &self.header {
                let header = temp.0.join("krygo.h");
                if let Err(e) =
                    fs::write(&header, binary.header).and_then(|_| install(&header, path))
                {
                    let _ = fs::remove_file(&dest);
                    return Err(path_error(path, e));
                }
            }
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
                .status()
                .map_err(|e| path_error(&program, e))?
        };
        Ok(status
            .code()
            .and_then(|n| u8::try_from(n).ok())
            .unwrap_or(1))
    }
}

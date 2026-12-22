//! Read-only development commands. Watch never executes the application.
use super::{bad_args, env, fs, manifest, path_error, Command, OsString, Path, PathBuf, Result};
use std::{collections::BTreeMap, io::Write, time::Duration};

pub(super) fn doctor(args: &[OsString]) -> Result<u8> {
    let json = match args {
        [] => false,
        [a] if a == "--json" => true,
        _ => return Err(bad_args()),
    };
    let platform = format!("{}-{}", env::consts::OS, env::consts::ARCH);
    let direct = krygo::Backend::local().is_some();
    let mut checks = Vec::new();
    for (key, name) in [
        ("RUSTC", "rustc"),
        ("CARGO", "cargo"),
        ("CC", if cfg!(windows) { "gcc" } else { "cc" }),
        ("", "node"),
        ("", "git"),
        ("", "curl"),
    ] {
        let exe = if key.is_empty() {
            OsString::from(name)
        } else {
            env::var_os(key).unwrap_or_else(|| name.into())
        };
        let version = Command::new(exe)
            .arg("--version")
            .output()
            .ok()
            .filter(|r| r.status.success())
            .and_then(|r| {
                String::from_utf8_lossy(&r.stdout)
                    .lines()
                    .next()
                    .map(str::to_owned)
            });
        checks.push((name, version));
    }
    let version = env!("CARGO_PKG_VERSION");
    if json {
        let tools = checks
            .iter()
            .map(|(name, version)| {
                format!(
                    "\"{name}\":{}",
                    version
                        .as_deref()
                        .map(super::json_string)
                        .unwrap_or_else(|| "null".into())
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        println!(
            r#"{{"version":"{version}","platform":"{platform}","direct":{direct},"tools":{{{tools}}}}}"#
        );
    } else {
        println!("krygo {version}  {platform}\ndirect encoder  {direct}");
        for (name, version) in checks {
            println!("{name:<8} {}", version.as_deref().unwrap_or("unavailable"))
        }
    }
    Ok(0)
}

pub(super) fn lint(args: &[OsString]) -> Result<u8> {
    let mut source = None;
    let mut json = false;
    for arg in args {
        if arg == "--json" && !json {
            json = true
        } else if !arg.to_string_lossy().starts_with('-') && source.is_none() {
            source = Some(Path::new(arg))
        } else {
            return Err(bad_args());
        }
    }
    let project = manifest::Project::open(source.unwrap_or(Path::new("")))?;
    let entry = &project.entry;
    let root = entry.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let mut files = vec![entry.clone()];
    let src = fs::read_to_string(entry).map_err(|e| path_error(entry, e))?;
    let result = krygo::lint_package(root, &src, &project.packages(), |name| {
        let path = project.module(name)?;
        let text = fs::read_to_string(&path).map_err(|e| path_error(&path, e))?;
        files.push(path);
        Ok(text)
    });
    let diagnostics = result.unwrap_or_else(|d| vec![d]);
    let mut rows = vec![];
    for d in &diagnostics {
        let path = &files[d.at.file];
        if json {
            rows.push(super::diagnostic_json(path, d))
        } else {
            println!(
                "{}:{}:{} [{}] {}",
                path.display(),
                d.at.line,
                d.at.column,
                d.code,
                d.message
            )
        }
    }
    if json {
        println!("[{}]", rows.join(","))
    } else {
        println!("{} findings", diagnostics.len())
    }
    Ok(u8::from(!diagnostics.is_empty()))
}

type Files = BTreeMap<PathBuf, Option<Vec<u8>>>;

fn observe(path: &Path, files: &mut Files) -> Result<String> {
    let bytes = fs::read(path).map_err(|e| path_error(path, e))?;
    let text = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    files.insert(path.to_owned(), Some(text.as_bytes().to_vec()));
    Ok(text)
}

// Keep a typed session across edits. Resolve the graph again after every
// change, including manifest and lockfile replacements.
pub(super) fn watch(args: &[OsString]) -> Result<u8> {
    let mut path = None;
    let mut once = false;
    let mut delay = 250;
    let mut args = args.iter();
    while let Some(a) = args.next() {
        match a.to_str() {
            Some("--once") if !once => once = true,
            Some("--interval") => {
                delay = args
                    .next()
                    .and_then(|v| v.to_str()?.parse().ok())
                    .filter(|n| (25..=60000).contains(n))
                    .ok_or_else(bad_args)?
            }
            Some(s) if !s.starts_with('-') && path.is_none() => path = Some(Path::new(a)),
            _ => return Err(bad_args()),
        }
    }
    let path = path.unwrap_or(Path::new("."));
    let mut session = krygo::CompilerSession::default();
    let mut previous_error = None;
    loop {
        let mut files = Files::new();
        let result = (|| -> Result<_> {
            let project = manifest::Project::open(path)?;
            let entry = &project.entry;
            let parent = entry.parent().unwrap_or(Path::new("."));
            for name in ["krygo.toml", "krygo.lock"] {
                files.insert(parent.join(name), fs::read(parent.join(name)).ok());
            }
            let root = entry.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let src = observe(entry, &mut files)?;
            let mut paths = vec![entry.clone()];
            let checked = session
                .check(root, &src, &project.packages(), |name| {
                    let file = project.module(name)?;
                    let text = observe(&file, &mut files)?;
                    paths.push(file);
                    Ok(text)
                })
                .map_err(|d| {
                    format!(
                        "{}:{}:{} [{}] {}",
                        paths[d.at.file].display(),
                        d.at.line,
                        d.at.column,
                        d.code,
                        d.message
                    )
                })?;
            Ok(checked.bodies)
        })();
        match &result {
            Ok(n) => println!("checked {n} bodies"),
            Err(msg) if previous_error.as_ref() != Some(msg) => eprintln!("{msg}"),
            _ => {}
        }
        previous_error = result.as_ref().err().cloned();
        std::io::stdout().flush().map_err(|e| e.to_string())?;
        if once {
            return Ok(u8::from(result.is_err()));
        }
        loop {
            std::thread::sleep(Duration::from_millis(delay));
            if result.is_err()
                || files.iter().any(|(file, old)| {
                    file.is_symlink() || fs::read(file).ok().as_ref() != old.as_ref()
                })
            {
                break;
            }
        }
    }
}

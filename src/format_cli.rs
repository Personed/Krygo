use super::{fs, io, path_error, OsString, Path, PathBuf, Result};
use std::io::{Read, Write};

fn collect(path: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let meta = fs::symlink_metadata(path).map_err(|e| path_error(path, e))?;
    if meta.is_symlink() {
        return Err("fmt does not follow links".into());
    }
    if meta.is_file() {
        files.push(path.into());
        return Ok(());
    }
    if !meta.is_dir() {
        return Err("expected a file or directory".into());
    }
    for entry in fs::read_dir(path).map_err(|e| path_error(path, e))? {
        let item = entry.map_err(|e| path_error(path, e))?;
        let ty = item.file_type().map_err(|e| path_error(path, e))?;
        let name = item.file_name();
        let name = name.to_string_lossy();
        if ty.is_dir() && !name.starts_with('.') && !matches!(&*name, "node_modules" | "target") {
            collect(&item.path(), files)?
        } else if ty.is_file() && name.ends_with(".kg") {
            files.push(item.path())
        }
    }
    Ok(())
}

pub fn stdin() -> Result<String> {
    let mut data = String::new();
    io::stdin()
        .read_to_string(&mut data)
        .map_err(|e| e.to_string())?;
    Ok(data)
}
fn render(path: &Path, source: &str) -> Result<String> {
    let format =
        |s: &str| krygo::format_source(s).map_err(|e| e.render(&path.to_string_lossy(), s));
    let text = format(source)?;
    if format(&text)? != text {
        return Err(format!("{}: formatter did not converge", path.display()));
    }
    Ok(text)
}
fn install(path: &Path, text: &str) -> Result<()> {
    let permissions = fs::metadata(path)
        .map_err(|e| path_error(path, e))?
        .permissions();
    if permissions.readonly() {
        return Err(format!("{}: read-only source", path.display()));
    }
    let temp = path.with_file_name(format!(".krygo-fmt-{}.tmp", std::process::id()));
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)
        .map_err(|e| path_error(&temp, e))?;
    let result = f
        .set_permissions(permissions)
        .and_then(|_| f.write_all(text.as_bytes()))
        .and_then(|_| f.sync_all());
    drop(f);
    if let Err(e) = result.and_then(|_| fs::rename(&temp, path)) {
        let _ = fs::remove_file(temp);
        return Err(path_error(path, e));
    }
    Ok(())
}

pub fn run(args: &[OsString]) -> Result<u8> {
    if matches!(args,[arg] if arg=="--stdin") {
        print!("{}", render(Path::new("<stdin>"), &stdin()?)?);
        return Ok(0);
    }
    let mut check = false;
    let mut target = None;
    for arg in args {
        if arg == "--check" && !check {
            check = true
        } else if !arg.to_string_lossy().starts_with('-') && target.is_none() {
            target = Some(Path::new(arg))
        } else {
            return Err("usage: krygo fmt [--check] [PATH] or krygo fmt --stdin".into());
        }
    }
    let mut files = vec![];
    collect(target.unwrap_or(Path::new(".")), &mut files)?;
    files.sort();
    // Parse the entire selection before modifying the first file.
    let mut changed = vec![];
    for path in files {
        let source = fs::read_to_string(&path).map_err(|e| path_error(&path, e))?;
        let text = render(&path, &source)?;
        if source != text {
            changed.push((path, text))
        }
    }
    for (path, text) in &changed {
        if !check {
            install(path, text)?
        }
        println!("{}", path.display());
    }
    Ok(u8::from(check && !changed.is_empty()))
}

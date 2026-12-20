//! A registry is a Git index. Adding a catalog entry saves a
//! regular Git dependency so restoring a lock never requires the index.
use super::*;
use std::ffi::OsString;

const DEFAULT: &str = "https://github.com/Personed/Krygo.git";
const INDEX: &str = "krygo-index";

struct Entry<'a> {
    source: &'a str,
    description: &'a str,
}

fn catalog<'a>(data: &'a str, host: &str) -> Result<BTreeMap<&'a str, Entry<'a>>> {
    let mut lines = data.lines();
    if lines.next() != Some("krygo-index 1") {
        return Err("unsupported registry index".into());
    }
    let mut entries = BTreeMap::new();
    for (i, line) in lines.enumerate() {
        let error = || format!("invalid registry entry on line {}", i + 2);
        let mut fields = line.split('\t');
        let (Some(name), Some(source), Some(description), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(error());
        };
        if !krygo::is_identifier(name)
            || name == "std"
            || entries.contains_key(name)
            || resolve::origin(source) != Some(host)
            || description.is_empty()
            || description.chars().any(char::is_control)
        {
            return Err(error());
        }
        entries.insert(
            name,
            Entry {
                source,
                description,
            },
        );
    }
    Ok(entries)
}

fn index(repository: &str) -> Result<String> {
    let src = remote(repository)
        .filter(|s| s.subdir.is_empty())
        .ok_or("invalid Git registry address or revision")?;
    let (tmp, commit) = fetch_revision(&src, None)?;
    let row = git_text(&tmp.0, &["ls-tree", "-l", &commit, "--", INDEX])?;
    let fields: Vec<_> = row.split_whitespace().collect();
    let ["100644" | "100755", "blob", id, size, INDEX] = fields.as_slice() else {
        return Err("registry needs a regular krygo-index file".into());
    };
    if size.parse::<u64>().unwrap_or(u64::MAX) > MAX_SOURCE {
        return Err("registry index exceeds 1 MiB".into());
    }
    git_text(&tmp.0, &["cat-file", "blob", id])
}

pub fn command(install: bool, args: &[OsString]) -> Result<()> {
    let usage = "expected a name or search term, optional --registry URL and --rev REF, and --version RANGE for add";
    let mut args = args.iter().map(|s| s.to_str().ok_or(usage)).peekable();
    let term = if matches!(args.peek(), Some(Ok(s)) if !s.starts_with('-')) {
        args.next().unwrap()?
    } else {
        ""
    };
    if install && (!krygo::is_identifier(term) || term == "std") {
        return Err("expected a package name".into());
    }
    let (mut url, mut revision, mut requirement) = (None, None, None);
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(usage)??;
        match flag? {
            "--registry" if url.is_none() => url = Some(value),
            "--rev" if revision.is_none() => revision = Some(value),
            "--version" if install && requirement.is_none() => {
                if version(value.strip_prefix(['~', '^']).unwrap_or(value)).is_none() {
                    return Err("expected a stable tag or version range".into());
                }
                requirement = Some(value);
            }
            _ => return Err(usage.into()),
        }
    }
    let repo = format!(
        "git+{}#{}",
        url.unwrap_or(DEFAULT),
        revision.unwrap_or("HEAD")
    );
    let host = resolve::origin(&repo).ok_or("invalid Git registry address or revision")?;
    let data = index(&repo)?;
    let entries = catalog(&data, host)?;
    if !install {
        let query = term.to_lowercase();
        for (name, entry) in entries {
            if name.to_lowercase().contains(&query)
                || entry.description.to_lowercase().contains(&query)
            {
                println!("{name}\t{}\t{}", entry.source, entry.description);
            }
        }
        return Ok(());
    }
    let entry = entries
        .get(term)
        .ok_or_else(|| format!("package '{term}' is absent from the registry"))?;
    let source = match requirement {
        None => entry.source.to_owned(),
        Some(rev) => {
            let dep = remote(entry.source).unwrap();
            let prefix = if rev.starts_with(['^', '~']) {
                ""
            } else {
                "refs/tags/"
            };
            let mut selected = format!("git+{}#{prefix}{rev}", dep.url);
            if !dep.subdir.is_empty() {
                selected.push(':');
                selected.push_str(dep.subdir);
            }
            selected
        }
    };
    manifest::change(term, Some(&source))
}

/// Publish an immutable, downloadable library to a Git index checkout.
/// A push is opt-in, limited to the index in a clean working tree.
pub fn publish(mut args: &[&str]) -> Result<()> {
    let mut options = BTreeMap::new();
    let mut dry = false;
    let mut push = false;
    while let [key, tail @ ..] = args {
        args = tail;
        match *key {
            "--dry-run" => dry = true,
            "--push" => push = true,
            "--registry" | "--git" | "--rev" | "--subdir" | "--description" => {
                let (&value, tail) = args.split_first().ok_or_else(crate::bad_args)?;
                if options.insert(*key, value).is_some()
                    || value.is_empty()
                    || value.chars().any(char::is_control)
                {
                    return Err(crate::bad_args());
                }
                args = tail;
            }
            _ => return Err(crate::bad_args()),
        }
    }
    if dry && push {
        return Err(crate::bad_args());
    }
    let required = |n| {
        options
            .get(n)
            .copied()
            .ok_or_else(|| format!("missing {n}"))
    };
    let dir = Path::new(required("--registry")?);
    let url = required("--git")?;
    let description = required("--description")?;
    let root = Path::new(".");
    let m = Manifest::load(root)?.ok_or("no krygo.toml")?;
    if m.entry != "lib.kg" {
        return Err("publish requires a library with entry lib.kg".into());
    }
    let rev = options
        .get("--rev")
        .map_or_else(|| format!("v{}", m.version), |s| s.to_string());
    let sub = options
        .get("--subdir")
        .map_or_else(String::new, |s| format!(":{s}"));
    let source = format!("git+{url}#{rev}{sub}");
    let host = resolve::origin(&source).ok_or("invalid package source")?;
    let path = dir.join(INDEX);
    if !dir.is_dir() || path.is_symlink() {
        return Err("invalid registry checkout".into());
    }
    let old = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => "krygo-index 1\n".into(),
        Err(e) => return Err(e.to_string()),
    };
    let catalog_before = catalog(&old, host)?;
    if let Some(entry) = catalog_before.get(m.name.as_str()) {
        let current = remote(entry.source).unwrap();
        let next = remote(&source).unwrap();
        if (current.url, current.subdir) != (next.url, next.subdir) {
            return Err("package name already belongs to another source".into());
        }
    }
    if push {
        let origin = git_text(dir, &["remote", "get-url", "--push", "origin"])?;
        if resolve::origin(&format!("git+{}#HEAD", origin.trim())) != Some(host)
            || !git_text(dir, &["status", "--porcelain"])?.is_empty()
            || !git_text(dir, &["rev-parse", "--show-prefix"])?
                .trim()
                .is_empty()
        {
            return Err(
                "--push requires a clean registry root and same-origin HTTPS remote".into(),
            );
        }
    }
    let (pin, files) = download(&source, None)?;
    let metadata = files.get("krygo.toml").ok_or("remote has no krygo.toml")?;
    let published = Manifest::parse(std::str::from_utf8(metadata).map_err(|e| e.to_string())?)?;
    if published.name != m.name || published.version != m.version || published.entry != "lib.kg" {
        return Err("remote package identity differs from local manifest".into());
    }
    for (file, bytes) in &files {
        let local = fs::read(file).map_err(|e| e.to_string())?;
        let normalize = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
        if normalize(bytes) != normalize(&local) {
            return Err(format!("remote file differs from {file}"));
        }
    }
    // Validate the advertised snapshot in isolation, excluding untracked
    // local modules. Resolve only dependencies on this registry's host.
    let tmp = Scratch::create()?;
    for (name, data) in files {
        let p = tmp.0.join(name);
        fs::create_dir_all(p.parent().unwrap())
            .and_then(|_| fs::write(&p, data))
            .map_err(|e| e.to_string())?;
    }
    if published
        .dependencies
        .values()
        .any(|s| resolve::origin(s) != Some(host))
    {
        return Err("published dependencies must use same-origin Git sources".into());
    }
    for cmd in ["fetch", "check", "test"] {
        if cmd == "fetch" && published.dependencies.is_empty() {
            continue;
        }
        let output = Command::new(env::current_exe().map_err(|e| e.to_string())?)
            .current_dir(&tmp.0)
            .arg(cmd)
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            if cmd == "test"
                && String::from_utf8_lossy(&output.stderr)
                    .lines()
                    .next()
                    .is_some_and(|l| l.ends_with("error[E025] no tests in this file"))
            {
                continue;
            }
            return Err(format!(
                "package {cmd} failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }
    let row = format!("{}\tgit+{url}#{}{sub}\t{description}", m.name, pin.commit);
    let mut lines = old
        .lines()
        .skip(1)
        .filter(|l| l.split('\t').next() != Some(&m.name))
        .collect::<Vec<_>>();
    lines.push(&row);
    lines.sort_unstable();
    let next = format!("krygo-index 1\n{}\n", lines.join("\n"));
    catalog(&next, host)?;
    if next.len() as u64 > MAX_SOURCE {
        return Err("index too large".into());
    }
    println!("{row}");
    if dry {
        return Ok(());
    }
    if old != next {
        manifest::replace(&path, &next)?;
        if push {
            for args in [
                vec!["add", "--", INDEX],
                vec![
                    "commit",
                    "-m",
                    &format!("Publish {} {}", m.name, m.version),
                    "--",
                    INDEX,
                ],
            ] {
                if !Command::new("git")
                    .current_dir(dir)
                    .args(args)
                    .status()
                    .map_err(|e| e.to_string())?
                    .success()
                {
                    return Err("registry commit failed".into());
                }
            }
        }
    }
    if push
        && !Command::new("git")
            .current_dir(dir)
            .args(["push", "origin", "HEAD"])
            .status()
            .map_err(|e| e.to_string())?
            .success()
    {
        return Err("registry push failed, commit retained locally".into());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_all_rows_before_matching_an_entry() {
        let row = "cup\tgit+https://host/repo.git#^1.0.0:lib\tCup results";
        let ok = format!("krygo-index 1\n{row}\n");
        assert!(catalog(&ok, "https://host").is_ok());
        for invalid in [
            format!("{ok}{row}"),
            ok.replace("host", "elsewhere"),
            ok.replace("Cup", "\x1b"),
            ok.replace("lib", "../lib"),
            ok.replace("cup", "std"),
        ] {
            assert!(catalog(&invalid, "https://host").is_err());
        }
    }
}

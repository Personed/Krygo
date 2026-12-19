//! A registry is a read-only Git index. Adding a catalog entry saves a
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

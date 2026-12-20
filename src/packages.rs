//! Git-backed, source-only packages. Only search/add/fetch/update/outdated/publish access the network.
//! The compiler checks a snapshot against the lock before loading any modules.
use super::{
    env, fs, io,
    manifest::{self, Manifest},
    Command, Path, PathBuf, Result, Scratch,
};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::process::Stdio;

const LOCK: &str = "krygo.lock";
const HEADER: &str = "krygo-lock 1";
const MAX_SOURCE: u64 = 1024 * 1024;
const MAX_PACKAGE: u64 = 8 * MAX_SOURCE;
type Sources = BTreeMap<String, Vec<u8>>;
type Pins = BTreeMap<String, Pin>;

#[derive(Clone, Debug, PartialEq)]
struct Pin {
    source: String,
    commit: String,
    snapshot: String,
}
struct Remote<'a> {
    url: &'a str,
    revision: &'a str,
    subdir: &'a str,
}
fn oid(s: &str) -> bool {
    matches!(s.len(), 40 | 64) && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn component(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with(['-', '.'])
        && !s.ends_with('.')
        && !s.contains("..")
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}
fn version(s: &str) -> Option<[u64; 3]> {
    let parts = s
        .strip_prefix('v')
        .unwrap_or(s)
        .split('.')
        .map(|v| {
            if v.is_empty()
                || !v.bytes().all(|b| b.is_ascii_digit())
                || (v.len() > 1 && v.starts_with('0'))
            {
                return None;
            }
            v.parse().ok()
        })
        .collect::<Option<Vec<_>>>()?;
    parts.try_into().ok()
}
fn fixed(base: [u64; 3], tilde: bool) -> usize {
    if tilde {
        2
    } else {
        base.iter().position(|&v| v != 0).map_or(3, |i| i + 1)
    }
}
fn compatible(base: [u64; 3], candidate: [u64; 3], tilde: bool) -> bool {
    let prefix = fixed(base, tilde);
    candidate >= base && candidate[..prefix] == base[..prefix]
}

fn remote(value: &str) -> Option<Remote<'_>> {
    let (url, selector) = value.strip_prefix("git+")?.split_once('#')?;
    let (revision, subdir) = selector.split_once(':').unwrap_or((selector, ""));
    let (scheme, rest) = url.split_once("://")?;
    let (authority, path) = rest.split_once('/')?;
    let (host, port) = authority
        .split_once(':')
        .map_or((authority, None), |(h, p)| (h, Some(p)));
    if !(scheme == "https" || (scheme == "http" && host == "127.0.0.1" && port.is_some()))
        || !host.split('.').all(component)
        || port.is_some_and(|v| v.parse::<u16>().unwrap_or(0) == 0)
        || !path.split('/').all(component)
        || (!subdir.is_empty() && !subdir.split('/').all(component))
    {
        return None;
    }
    if revision.starts_with(['^', '~']) {
        version(&revision[1..])?;
    } else if !revision.split('/').all(component) {
        return None;
    }
    Some(Remote {
        url,
        revision,
        subdir,
    })
}
pub fn valid(value: &str) -> bool {
    remote(value).is_some()
}

fn read_pins(root: &Path) -> Result<Pins> {
    let path = root.join(LOCK);
    let raw = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Pins::new()),
        Err(e) => return Err(super::path_error(&path, e)),
    };
    let mut rows = raw.lines();
    if rows.next() != Some(HEADER) {
        return Err("unsupported krygo.lock".into());
    }
    let mut pins = Pins::new();
    for line in rows {
        let parts: Vec<_> = line.split('\t').collect();
        let [name, source, commit, snapshot] = parts.as_slice() else {
            return Err("malformed krygo.lock".into());
        };
        if !krygo::is_identifier(name)
            || !valid(source)
            || !oid(commit)
            || !oid(snapshot)
            || pins.contains_key(*name)
        {
            return Err("invalid or duplicate pin in krygo.lock".into());
        }
        pins.insert(
            name.to_string(),
            Pin {
                source: source.to_string(),
                commit: commit.to_string(),
                snapshot: snapshot.to_string(),
            },
        );
    }
    Ok(pins)
}
fn save_pins(pins: &Pins) -> Result<()> {
    let mut raw = format!("{HEADER}\n");
    for (name, pin) in pins {
        raw.push_str(&format!(
            "{name}\t{}\t{}\t{}\n",
            pin.source, pin.commit, pin.snapshot
        ));
    }
    manifest::replace(Path::new(LOCK), &raw)
}

// Honor a caller-supplied CA bundle in managed networks. Relative paths
// would resolve inside the temporary repository. No Git configuration,
// credentials or certificate verification overrides are inherited.
fn allow_env(key: &str, value: &std::ffi::OsStr) -> bool {
    let key = key.to_ascii_uppercase();
    !key.starts_with("GIT_") || (key == "GIT_SSL_CAINFO" && Path::new(value).is_absolute())
}

// No working tree, hooks, credential helpers or submodule recursion.
// Run in an isolated directory with only HTTPS and loopback HTTP enabled.
fn git(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    for (k, v) in env::vars_os() {
        if !allow_env(&k.to_string_lossy(), &v) {
            cmd.env_remove(k);
        }
    }
    cmd.current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ALLOW_PROTOCOL", "https:http")
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .args([
            "-c",
            "credential.helper=",
            "-c",
            "http.followRedirects=false",
            "-c",
            "http.lowSpeedLimit=1",
            "-c",
            "http.lowSpeedTime=30",
            "-c",
            "fetch.recurseSubmodules=false",
            "-c",
            "core.hooksPath=disabled-hooks",
        ])
        .stdin(Stdio::null());
    cmd
}
fn run(cmd: &mut Command) -> Result<Vec<u8>> {
    let out = cmd
        .output()
        .map_err(|e| format!("Git required for remote packages: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "Git failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}
fn git_text(dir: &Path, args: &[&str]) -> Result<String> {
    String::from_utf8(run(git(dir).args(args))?).map_err(|_| "non-UTF-8 Git output".into())
}
fn select(dir: &Path, src: &Remote<'_>) -> Result<String> {
    let rev = src.revision;
    if !rev.starts_with(['^', '~']) {
        return Ok(rev.to_owned());
    }
    let base = version(&rev[1..]).unwrap();
    let tags = git_text(dir, &["ls-remote", "--refs", "--tags", src.url])?;
    tags.lines()
        .filter_map(|line| {
            let (_, name) = line.split_once("\trefs/tags/")?;
            let v = version(name)?;
            compatible(base, v, rev.starts_with('~')).then_some((v, name))
        })
        .max()
        .map(|(_, name)| format!("refs/tags/{name}"))
        .ok_or_else(|| format!("no stable Git tag satisfies {rev}"))
}

fn checked_name(path: &str) -> bool {
    path.strip_suffix(".kg")
        .is_some_and(|s| s.split('/').all(krygo::is_identifier))
}
fn insert(files: &mut Sources, name: &str, bytes: Vec<u8>) -> Result<()> {
    if files.len() >= 256
        || (name != "krygo.toml" && !checked_name(name))
        || std::str::from_utf8(&bytes).is_err()
        || bytes.len() as u64 > MAX_SOURCE
        || files.values().map(|f| f.len() as u64).sum::<u64>() + bytes.len() as u64 > MAX_PACKAGE
    {
        return Err(format!("unsupported or oversized Krygo source: {name}"));
    }
    files.insert(name.into(), bytes);
    Ok(())
}

// Read an explicitly selected revision without checking out package code.
fn fetch_revision(src: &Remote<'_>, locked: Option<&Pin>) -> Result<(Scratch, String)> {
    let temp = Scratch::create()?;
    let dir = &temp.0;
    git_text(dir, &["init", "--bare", "--quiet", "--template="])?;
    let revision = match locked {
        Some(pin) => pin.commit.clone(),
        None => select(dir, src)?,
    };
    let mut fetch = git(dir);
    fetch.args(["fetch", "--quiet", "--no-tags", "--no-recurse-submodules"]);
    // The loopback transport also supports static Git fixtures.
    if src.url.starts_with("https://") {
        fetch.arg("--depth=1");
    }
    run(fetch.args(["--", src.url, &revision]))?;
    let commit = git_text(dir, &["rev-parse", "--verify", "FETCH_HEAD^{commit}"])?
        .trim()
        .to_string();
    if !oid(&commit) || (oid(&revision) && !commit.eq_ignore_ascii_case(&revision)) {
        return Err("unexpected Git revision".into());
    }
    Ok((temp, commit))
}

fn download(source: &str, locked: Option<&Pin>) -> Result<(Pin, Sources)> {
    let src = remote(source).ok_or("expected a public HTTPS Git URL and a valid revision")?;
    let (temp, commit) = fetch_revision(&src, locked)?;
    let dir = &temp.0;
    let tree = if src.subdir.is_empty() {
        commit.clone()
    } else {
        format!("{commit}:{}", src.subdir)
    };
    let listing = git_text(dir, &["ls-tree", "-rl", &tree])?;
    let mut files = Sources::new();
    for line in listing.lines() {
        let (info, path) = line.split_once('\t').ok_or("invalid Git tree")?;
        if path != "krygo.toml" && !path.ends_with(".kg") {
            continue;
        }
        let parts: Vec<_> = info.split_whitespace().collect();
        let [mode, "blob", id, size] = parts.as_slice() else {
            return Err("invalid source object".into());
        };
        if !matches!(*mode, "100644" | "100755")
            || size.parse::<u64>().unwrap_or(u64::MAX) > MAX_SOURCE
        {
            return Err(format!("invalid file type or size: {path}"));
        }
        insert(
            &mut files,
            path,
            run(git(dir).args(["cat-file", "blob", id]))?,
        )?;
    }
    if !files.contains_key("lib.kg") {
        return Err("remote package must contain lib.kg".into());
    }
    // A pre-0.5 lock can describe the same commit without its manifest.
    // Restore exactly that snapshot until an explicit update adopts the graph.
    if let Some(old) = locked {
        if files.contains_key("krygo.toml") && fingerprint(&files)? != old.snapshot {
            files.remove("krygo.toml");
        }
    }
    let pin = Pin {
        source: source.into(),
        commit,
        snapshot: fingerprint(&files)?,
    };
    if locked.is_some_and(|p| p != &pin) {
        return Err("download does not match krygo.lock".into());
    }
    Ok((pin, files))
}

// Git identifies a canonical byte sequence independently of the host's
// checkout settings. A modified cache must never silently change a build.
fn fingerprint(files: &Sources) -> Result<String> {
    let tmp = Scratch::create()?;
    let mut cmd = git(&tmp.0);
    let mut child = cmd
        .args(["hash-object", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Git required for remote packages: {e}"))?;
    let mut stdin = child.stdin.take().unwrap();
    let result = (|| -> io::Result<()> {
        for (name, data) in files {
            writeln!(stdin, "{name}\t{}", data.len())?;
            stdin.write_all(data)?;
        }
        Ok(())
    })();
    drop(stdin);
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    result.map_err(|e| e.to_string())?;
    let id = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if !out.status.success() || !oid(&id) {
        return Err("could not identify source snapshot".into());
    }
    Ok(id)
}

fn load_snapshot(dir: &Path, prefix: &str, files: &mut Sources) -> Result<()> {
    if prefix.len() > 2048 {
        return Err("excessive package nesting".into());
    }
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if ty.is_dir() {
            load_snapshot(&entry.path(), &format!("{name}/"), files)?
        } else if ty.is_file() && entry.metadata().map_err(|e| e.to_string())?.len() <= MAX_SOURCE {
            insert(
                files,
                &name,
                fs::read(entry.path()).map_err(|e| e.to_string())?,
            )?
        } else {
            return Err(format!("invalid package cache entry: {name}"));
        }
    }
    Ok(())
}
fn cached(root: &Path, pin: &Pin, source: Option<&Sources>) -> Result<PathBuf> {
    let parent = root.join(".krygo");
    let folder = parent.join(&pin.snapshot);
    if parent.is_symlink() || folder.is_symlink() {
        return Err("links in the package cache are not allowed".into());
    }
    if !folder.exists() {
        let files = source.ok_or("missing package cache, run krygo fetch --locked")?;
        if !parent.exists() {
            fs::create_dir(&parent).map_err(|e| e.to_string())?
        }
        let tmp = parent.join(format!(".fetch-{}", std::process::id()));
        fs::create_dir(&tmp).map_err(|e| e.to_string())?;
        let write = || -> io::Result<()> {
            for (name, bytes) in files {
                let path = tmp.join(name);
                fs::create_dir_all(path.parent().unwrap())?;
                fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(path)?
                    .write_all(bytes)?;
            }
            fs::rename(&tmp, &folder)
        };
        if let Err(e) = write() {
            let _ = fs::remove_dir_all(tmp);
            return Err(e.to_string());
        }
    }
    let mut files = Sources::new();
    load_snapshot(&folder, "", &mut files)?;
    if !files.contains_key("lib.kg") || fingerprint(&files)? != pin.snapshot {
        return Err(format!(
            "modified package cache at {}. Move it aside and run krygo fetch --locked",
            folder.display()
        ));
    }
    Ok(folder)
}

mod range;
pub mod registry;
mod resolve;
pub use resolve::{edit, installed, sync, Libraries};
pub fn outdated(json: bool) -> Result<()> {
    let root = Path::new(".");
    let m = Manifest::load(root)?.ok_or("no krygo.toml")?;
    let libraries = installed(root, &m)?;
    let mut rows = Vec::new();
    for (name, pin) in read_pins(root)? {
        if !libraries.paths.contains_key(&name) {
            continue;
        }
        let src = remote(&pin.source).ok_or("invalid lock source")?;
        if oid(src.revision) {
            continue;
        }
        let (_temp, commit) = fetch_revision(&src, None)?;
        if commit != pin.commit {
            if json {
                use super::json_string as quote;
                rows.push(format!(
                    r#"{{"name":{},"locked":{},"available":{},"source":{}}}"#,
                    quote(&name),
                    quote(&pin.commit),
                    quote(&commit),
                    quote(&pin.source)
                ))
            } else {
                println!("{}\t{}\t{}", name, pin.commit, commit)
            }
        }
    }
    if json {
        println!("[{}]", rows.join(","))
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_an_absolute_git_ca_bundle_is_inherited() {
        let bundle = env::current_dir().unwrap().join("certs.pem");
        assert!(allow_env("GIT_SSL_CAINFO", bundle.as_os_str()));
        assert!(!allow_env("GIT_SSL_CAINFO", "relative.pem".as_ref()));
        for key in [
            "GIT_SSL_NO_VERIFY",
            "git_ssl_no_verify",
            "GIT_CONFIG_GLOBAL",
            "GIT_ASKPASS",
        ] {
            assert!(!allow_env(key, bundle.as_os_str()));
        }
    }
    #[test]
    fn stable_versions_and_zero_major_ranges() {
        assert!(compatible([1, 2, 3], [1, 9, 0], false));
        assert!(!compatible([1, 2, 3], [1, 3, 0], true));
        assert!(!compatible([0, 1, 0], [0, 2, 0], false));
        assert!(!compatible([0, 0, 1], [0, 0, 2], false));
        assert_eq!(version("v1.2.3"), Some([1, 2, 3]));
        assert_eq!(version("1.2.3-dev"), None);
    }
    #[test]
    fn accepts_only_public_https_or_loopback_git_urls() {
        assert!(valid(
            "git+https://github.com/Personed/Krygo.git#main:examples/library"
        ));
        for src in [
            "git+file:///tmp#main",
            "git+https://x@y/z#HEAD",
            "git+http://other/repo#tag",
            "git+https://host/x#--bad",
            "git+https://host/x#main:../bad",
            "git+https://host/x#^1",
        ] {
            assert!(!valid(src), "{src}")
        }
    }
}

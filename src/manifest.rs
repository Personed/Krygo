//! The CLI owns paths and manifest I/O. Only the small, documented subset of
//! TOML is accepted, so typos and unsupported settings can't go unnoticed.
use super::packages;
use super::{fs, io, path_error, OpenOptions, Path, PathBuf, Result, STARTER};
use krygo::is_identifier;
use std::collections::BTreeMap;
use std::io::Write;

const FILE: &str = "krygo.toml";
const LIBRARY: &str = r#"pub fn double(n: Int) -> Int {
    return n * 2
}

test "double" {
    assert_eq(double(21), 42)
}
"#;

#[derive(Default)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub entry: String,
    pub dependencies: BTreeMap<String, String>,
    section: Option<usize>,
    lines: BTreeMap<String, usize>,
}
fn relative(s: &str) -> bool {
    !s.contains(['\\', ':', '"', '#'])
        && !s.chars().any(char::is_control)
        && s.split('/')
            .all(|p| !p.is_empty() && !p.ends_with(['.', ' ']))
}
fn version(s: &str) -> bool {
    s.split('.').count() == 3
        && s.split('.').all(|p| {
            !p.is_empty()
                && p.bytes().all(|b| b.is_ascii_digit())
                && (p == "0" || !p.starts_with('0'))
        })
}

impl Manifest {
    pub(super) fn parse(source: &str) -> Result<Self> {
        let mut package = false;
        let mut deps = false;
        let mut result = Self::default();
        for (i, line) in source.lines().enumerate() {
            // This TOML subset has plain quoted values. A hash inside
            // a quoted Git selector is data, outside it starts a comment.
            let mut quoted = false;
            let end = line
                .char_indices()
                .find_map(|(offset, c)| {
                    if c == '"' {
                        quoted = !quoted
                    }
                    (c == '#' && !quoted).then_some(offset)
                })
                .unwrap_or(line.len());
            let line = line[..end].trim();
            let error = |msg: &str| format!("{FILE}:{}: {msg}", i + 1);
            match line {
                "" => continue,
                "[package]" if !package => {
                    package = true;
                    deps = false;
                    continue;
                }
                "[dependencies]" if result.section.is_none() => {
                    result.section = Some(i);
                    deps = true;
                    continue;
                }
                _ => {}
            }
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| error("expected a section or key = \"value\""))?;
            let key = key.trim();
            let value = value
                .trim()
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or_else(|| error("expected a quoted string"))?;
            if deps {
                if !is_identifier(key)
                    || key == "std"
                    || (if value.starts_with("git+") {
                        !packages::valid(value)
                    } else {
                        !relative(value)
                    })
                    || result
                        .dependencies
                        .insert(key.into(), value.into())
                        .is_some()
                {
                    return Err(error("invalid or duplicate dependency"));
                }
                result.lines.insert(key.into(), i);
            } else if package {
                match key {
                    "name" if result.name.is_empty() && is_identifier(value) => {
                        result.name = value.into()
                    }
                    "version" if result.version.is_empty() && version(value) => {
                        result.version = value.into()
                    }
                    "entry"
                        if result.entry.is_empty() && relative(value) && value.ends_with(".kg") =>
                    {
                        result.entry = value.into()
                    }
                    _ => {
                        return Err(error(&format!(
                            "invalid, unknown or duplicate package key '{key}'"
                        )))
                    }
                }
            } else {
                return Err(error("expected [package]"));
            }
        }
        if result.name.is_empty() || result.version.is_empty() {
            return Err(format!("{FILE}: [package] needs name and version"));
        }
        if result.entry.is_empty() {
            result.entry = "main.kg".into()
        }
        Ok(result)
    }
    pub fn load(dir: &Path) -> Result<Option<Self>> {
        let path = dir.join(FILE);
        match fs::read_to_string(&path) {
            Ok(s) => Self::parse(&s).map(Some),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(path_error(&path, e)),
        }
    }
}

pub struct Project {
    pub entry: PathBuf,
    root: Boundary,
    manifest: Option<Manifest>,
    libraries: packages::Libraries,
}
// A command resolves many children of the same root. Resolve the root
// lazily (a standalone stdin buffer may have no directory yet), but always
// canonicalize each target, including on warm cache hits.
pub(super) struct Boundary {
    root: PathBuf,
    base: std::cell::OnceCell<io::Result<PathBuf>>,
}
impl Boundary {
    pub(super) fn new(root: &Path) -> Self {
        Self {
            root: if root.as_os_str().is_empty() {
                ".".into()
            } else {
                root.into()
            },
            base: std::cell::OnceCell::new(),
        }
    }
    // Walking ordinary children avoids repeatedly resolving a long absolute
    // prefix on each editor invocation. Re-examine every component each time.
    // Links, junctions and non-normal components require the canonical check.
    fn ordinary(&self, path: &Path) -> Option<fs::Metadata> {
        let root = if self.root == Path::new(".") && path.is_relative() {
            Path::new("")
        } else {
            self.root.as_path()
        };
        let tail = path.strip_prefix(root).ok()?;
        let mut child = root.to_path_buf();
        let mut last = None;
        for part in tail.components() {
            let std::path::Component::Normal(name) = part else {
                return None;
            };
            child.push(name);
            let metadata = fs::symlink_metadata(&child).ok()?;
            if metadata.is_symlink() {
                return None;
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if metadata.file_attributes() & 0x400 != 0 {
                    return None;
                }
            }
            last = Some(metadata);
        }
        last
    }
    pub(super) fn regular_file(&self, path: &Path) -> Result<bool> {
        if let Some(meta) = self.ordinary(path) {
            return Ok(meta.is_file());
        }
        self.canonical(path)?;
        Ok(path.is_file())
    }
    pub(super) fn check(&self, path: &Path) -> Result<()> {
        if self.ordinary(path).is_some() {
            return Ok(());
        }
        self.canonical(path)
    }
    fn canonical(&self, path: &Path) -> Result<()> {
        let real = path.canonicalize().map_err(|e| path_error(path, e))?;
        let base = self
            .base
            .get_or_init(|| self.root.canonicalize())
            .as_ref()
            .map_err(|e| format!("{}: {e}", self.root.display()))?;
        if !real.starts_with(base) {
            return Err(format!("{}: path leaves the project", path.display()));
        }
        Ok(())
    }
}
impl Project {
    pub fn open(input: &Path) -> Result<Self> {
        let directory = input.is_dir() || input.as_os_str().is_empty();
        let root = if directory {
            input
        } else {
            input.parent().unwrap_or(Path::new(""))
        };
        let boundary = Boundary::new(root);
        let manifest = Manifest::load(root)?;
        let entry = if directory {
            let file = manifest.as_ref().map_or("main.kg", |m| m.entry.as_str());
            let path = root.join(file);
            if manifest.is_some() {
                boundary.check(&path)?
            }
            path
        } else {
            input.to_owned()
        };
        let libraries = match &manifest {
            Some(m) => packages::installed(root, m)?,
            None => packages::Libraries::default(),
        };
        Ok(Self {
            libraries,
            entry,
            root: boundary,
            manifest,
        })
    }
    pub fn tree(&self, json: bool) -> Result<()> {
        let m = self
            .manifest
            .as_ref()
            .ok_or("no krygo.toml, run krygo init")?;
        self.libraries.tree(m, json);
        Ok(())
    }
    pub fn info(&self) -> Result<()> {
        let m = self
            .manifest
            .as_ref()
            .ok_or("no krygo.toml, run krygo init")?;
        println!("{} {}\nentry {}", m.name, m.version, self.entry.display());
        for (name, dir) in &m.dependencies {
            let lib = self.module(&format!("{name}::lib"))?;
            if !lib.is_file() {
                return Err(format!("invalid library {name}"));
            }
            println!("{name} = {dir}");
        }
        for (parent, children) in &self.libraries.edges {
            if !children.is_empty() {
                println!("{parent} -> {}", children.join(", "));
            }
        }
        Ok(())
    }
    pub fn packages(&self) -> Vec<String> {
        self.libraries.paths.keys().cloned().collect()
    }
    pub fn module(&self, key: &str) -> Result<PathBuf> {
        let mut parts = key.split("::");
        let prefix = parts.next().unwrap();
        let mut path = if let Some(dir) = self.libraries.paths.get(prefix) {
            dir.clone()
        } else {
            self.entry.with_file_name(prefix)
        };
        path.extend(parts);
        path.set_extension("kg");
        self.root.check(&path)?;
        Ok(path)
    }
}

fn create(path: &Path, text: &str) -> Result<()> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| path_error(path, e))
}
pub fn init(dir: &Path, new: bool, library: bool) -> Result<()> {
    if new {
        fs::create_dir(dir).map_err(|e| path_error(dir, e))?
    }
    let path = dir.join(FILE);
    let dir_name = dir.canonicalize().map_err(|e| path_error(dir, e))?;
    let name = dir_name
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("app")
        .replace('-', "_");
    let name = if is_identifier(&name) { &name } else { "app" };
    let (file, starter) = if library {
        ("lib.kg", LIBRARY)
    } else {
        ("main.kg", STARTER)
    };
    create(&path,&format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nentry = \"{file}\"\n\n[dependencies]\n"))?;
    let entry = dir.join(file);
    if !entry.try_exists().map_err(|e| path_error(&entry, e))? {
        create(&entry, starter)?
    }
    let ignore = dir.join(".gitignore");
    if !ignore.try_exists().map_err(|e| path_error(&ignore, e))? {
        create(&ignore, "/.krygo/\n*.ktr\n/main\n/main.exe\n")?
    }
    println!("created {}", path.display());
    Ok(())
}

// Preserve comments and unrelated keys when editing the local package list.
// Validate the complete new document before replacing the old one.
pub fn change(name: &str, dir: Option<&str>) -> Result<()> {
    let path = Path::new(FILE);
    let source = fs::read_to_string(path).map_err(|e| path_error(path, e))?;
    let m = Manifest::parse(&source)?;
    let mut lines: Vec<_> = source.lines().map(str::to_owned).collect();
    if let Some(dir) = dir {
        if dir.starts_with("git+") && !packages::valid(dir) {
            return Err("expected a public HTTPS Git URL, revision or version range and optional subdirectory".into());
        }
        if !is_identifier(name) || name == "std" || (!packages::valid(dir) && !relative(dir)) {
            return Err("expected a package name and relative directory".into());
        }
        if m.dependencies.contains_key(name) {
            return Err(format!("dependency '{name}' already exists"));
        }
        if !packages::valid(dir) {
            let lib = Path::new(dir).join("lib.kg");
            Boundary::new(Path::new(".")).check(&lib)?;
            if !lib.is_file() {
                return Err("expected a local library with lib.kg".into());
            }
        }
        let pos = match m.section {
            Some(i) => i + 1,
            None => {
                lines.push("[dependencies]".into());
                lines.len()
            }
        };
        lines.insert(pos, format!("{name} = \"{dir}\""));
    } else {
        let index = m
            .lines
            .get(name)
            .ok_or_else(|| format!("unknown dependency '{name}'"))?;
        lines.remove(*index);
    }
    let next = lines.join(if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }) + "\n";
    let updated = Manifest::parse(&next)?;
    packages::edit(name, dir, path, &updated, &next)?;
    println!("updated {FILE}");
    Ok(())
}

pub fn replace(path: &Path, next: &str) -> Result<()> {
    let tmp = path.with_file_name(format!(".krygo-{}.tmp", std::process::id()));
    create(&tmp, next)?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(tmp);
        return Err(path_error(path, e));
    }
    Ok(())
}

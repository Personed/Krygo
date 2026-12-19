//! Resolve a flat namespace of local and pinned libraries. Traverse and
//! validate the entire graph before changing either piece of project metadata.
use super::*;

#[derive(Default)]
pub struct Libraries {
    pub paths: BTreeMap<String, PathBuf>,
    pub edges: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Copy)]
enum Mode<'a> {
    Offline,
    Fetch { locked: bool },
    Update(Option<&'a str>),
    Edit(Option<&'a str>),
}

struct Resolver<'a> {
    root: &'a Path,
    mode: Mode<'a>,
    old: &'a Pins,
    origins: BTreeSet<&'a str>,
    stack: Vec<String>,
    sources: BTreeMap<String, String>,
    pins: Pins,
    libs: Libraries,
}

fn origin(source: &str) -> Option<&str> {
    let url = remote(source)?.url;
    let start = url.find("://")? + 3;
    Some(&url[..start + url[start..].find('/')?])
}

impl<'a> Resolver<'a> {
    fn build(
        root: &'a Path,
        manifest: &'a Manifest,
        mode: Mode<'a>,
        old: &'a Pins,
    ) -> Result<Self> {
        let mut graph = Self {
            root,
            mode,
            old,
            origins: manifest
                .dependencies
                .values()
                .filter_map(|s| origin(s))
                .collect(),
            stack: vec![],
            sources: BTreeMap::new(),
            pins: Pins::new(),
            libs: Libraries::default(),
        };
        // Add may fetch the selected Git subtree only. Visit it before any
        // other root that happens to share its newly introduced children.
        if let Mode::Edit(Some(name)) = mode {
            graph.visit(root, name, &manifest.dependencies[name], true)?;
        }
        for (name, source) in &manifest.dependencies {
            graph.visit(
                root,
                name,
                source,
                !matches!(mode, Mode::Edit(_) | Mode::Offline),
            )?;
        }
        Ok(graph)
    }

    fn git_package(&mut self, name: &str, source: &str, allow_fetch: bool) -> Result<PathBuf> {
        let refresh = match self.mode {
            Mode::Update(only) => only.map_or(true, |target| target == name),
            _ => false,
        };
        let pin = self
            .old
            .get(name)
            .filter(|p| p.source == source && !refresh);
        if pin.is_none() && matches!(self.mode, Mode::Fetch { locked: true }) {
            return Err(format!("missing or stale lock entry for {name}"));
        }
        let (resolved, path) = if let Some(p) =
            pin.filter(|p| !allow_fetch || self.root.join(".krygo").join(&p.snapshot).exists())
        {
            (p.clone(), cached(self.root, p, None)?)
        } else if !allow_fetch {
            return Err(format!("{name} is not pinned, run krygo fetch"));
        } else {
            let (p, files) = download(source, pin)?;
            let folder = cached(self.root, &p, Some(&files))?;
            (p, folder)
        };
        self.pins.insert(name.into(), resolved);
        Ok(path)
    }

    fn visit(&mut self, parent: &Path, name: &str, source: &str, allow_fetch: bool) -> Result<()> {
        if self.stack.iter().any(|key| key == name) {
            return Err(format!(
                "cyclic dependency: {} -> {name}",
                self.stack.join(" -> ")
            ));
        }
        let git_origin = origin(source);
        let local = parent.join(source);
        let identity = if let Some(host) = git_origin {
            // Untrusted library manifests cannot silently introduce a new host,
            // port or protocol, including the HTTP loopback test transport.
            if !self.origins.contains(host) {
                return Err(format!("undeclared Git origin {host} for {name}. Declare the dependency in the root manifest"));
            }
            source.to_owned()
        } else {
            local.to_string_lossy().into_owned()
        };
        if let Some(existing) = self.sources.get(name) {
            if *existing != identity {
                return Err(format!(
                    "conflicting sources for dependency '{name}': {existing} and {identity}"
                ));
            }
            return Ok(());
        }
        if self.stack.len() >= 32 || self.sources.len() >= 128 {
            return Err("dependency graph exceeds 32 levels or 128 packages".into());
        }
        self.sources.insert(name.into(), identity);
        let path = if git_origin.is_some() {
            self.git_package(name, source, allow_fetch)?
        } else {
            let entry = local.join("lib.kg");
            manifest::within(self.root, &entry)?;
            if !entry.is_file() {
                return Err(format!("invalid library {name}"));
            }
            let file = local.join("krygo.toml");
            if file.exists() {
                manifest::within(self.root, &file)?;
            }
            local
        };
        if let Some(m) = Manifest::load(&path).map_err(|e| format!("{name}: {e}"))? {
            self.stack.push(name.into());
            for (child, dep) in &m.dependencies {
                if git_origin.is_some() && !valid(dep) {
                    return Err(format!(
                        "remote library {name} cannot reference local dependency {child}"
                    ));
                }
                self.visit(&path, child, dep, allow_fetch)?;
            }
            self.stack.pop();
            self.libs
                .edges
                .insert(name.into(), m.dependencies.into_keys().collect());
        }
        self.libs.paths.insert(name.into(), path);
        Ok(())
    }
}

pub fn installed(root: &Path, manifest: &Manifest) -> Result<Libraries> {
    let old = read_pins(root)?;
    Ok(Resolver::build(root, manifest, Mode::Offline, &old)?.libs)
}

pub fn sync(locked: bool, update: bool, only: Option<&str>) -> Result<()> {
    let root = Path::new(".");
    let m = Manifest::load(root)?.ok_or("no krygo.toml")?;
    let old = read_pins(root)?;
    if let Some(name) = only {
        if !old.contains_key(name) && !m.dependencies.get(name).is_some_and(|s| valid(s)) {
            return Err(format!("unknown Git dependency '{name}'"));
        }
    }
    let mode = if update {
        Mode::Update(only)
    } else {
        Mode::Fetch { locked }
    };
    let pins = Resolver::build(root, &m, mode, &old)?.pins;
    if let Some(name) = only {
        if !pins.contains_key(name) {
            return Err(format!("unknown Git dependency '{name}'"));
        }
    }
    if old != pins {
        if locked {
            return Err("stale krygo.lock".into());
        }
        save_pins(&pins)?;
    }
    for (name, pin) in pins {
        println!("{name} {}", pin.commit);
    }
    Ok(())
}

pub fn edit(
    name: &str,
    source: Option<&str>,
    manifest: &Path,
    updated: &Manifest,
    next: &str,
) -> Result<()> {
    let root = Path::new(".");
    let old = read_pins(root)?;
    let mode = Mode::Edit(source.filter(|s| valid(s)).map(|_| name));
    let pins = Resolver::build(root, updated, mode, &old)?.pins;
    let changed = pins != old;
    let had_lock = root.join(LOCK).exists();
    if changed {
        save_pins(&pins)?;
    }
    if let Err(e) = manifest::replace(manifest, next) {
        if changed {
            if had_lock {
                save_pins(&old)?;
            } else {
                fs::remove_file(LOCK).map_err(|err| err.to_string())?;
            }
        }
        return Err(e);
    }
    if let Some(pin) = pins.get(name) {
        println!("{name} {}", pin.commit);
    }
    Ok(())
}

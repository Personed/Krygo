//! Resolve a flat namespace of local and pinned libraries. Traverse and
//! validate the entire graph before changing either piece of project metadata.
use super::*;

#[derive(Default)]
pub struct Libraries {
    pins: Pins,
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
    requests: BTreeMap<String, Request>,
    libs: Libraries,
}

struct Request {
    source: String,
    local: Option<PathBuf>,
    fetch: bool,
}

pub(super) fn origin(source: &str) -> Option<&str> {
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
    ) -> Result<Libraries> {
        // Resolve siblings together so both arms of a diamond constrain a
        // shared package before its first download. A deeper import can still
        // narrow an earlier choice. Rebuild from the roots in that case so
        // dependencies of a discarded version never leak into the lock.
        let origins = manifest
            .dependencies
            .values()
            .filter_map(|s| origin(s))
            .collect::<BTreeSet<_>>();
        let mut hints: BTreeMap<_, _> = old
            .iter()
            .map(|(n, p)| (n.clone(), (p.source.clone(), false)))
            .collect();
        let boundary = manifest::Boundary::new(root);
        let mut fetched = BTreeMap::new();
        for _ in 0..32 {
            let mut graph = Self {
                root,
                mode,
                old,
                origins: origins.clone(),
                requests: BTreeMap::new(),
                libs: Libraries::default(),
            };
            for (name, source) in &manifest.dependencies {
                let fetch = match mode {
                    Mode::Edit(only) => only == Some(name.as_str()),
                    Mode::Offline => false,
                    _ => true,
                };
                graph.require(root, name, source, fetch)?;
            }
            let mut retry = false;
            for depth in 0..=32 {
                let next: Vec<_> = graph
                    .requests
                    .keys()
                    .filter(|name| !graph.libs.paths.contains_key(*name))
                    .cloned()
                    .collect();
                if next.is_empty() {
                    break;
                }
                if depth == 32 {
                    return Err("dependency graph exceeds 32 levels".into());
                }
                for name in next {
                    let request = &graph.requests[&name];
                    let mut fetch = request.fetch;
                    let git = request.local.is_none();
                    let mut has_manifest = true;
                    let path = if let Some(local) = &request.local {
                        let entry = local.join("lib.kg");
                        if !boundary.regular_file(&entry)? {
                            return Err(format!("invalid library {name}"));
                        }
                        let file = local.join("krygo.toml");
                        has_manifest =
                            file.try_exists().map_err(|e| crate::path_error(&file, e))?;
                        if has_manifest {
                            boundary.check(&file)?;
                        }
                        local.clone()
                    } else {
                        let source = &request.source;
                        let mut preferred = source.clone();
                        if let Some((hint, authorized)) = hints.get(&name) {
                            if range::intersect(source, hint).as_ref() == Some(hint) {
                                // A deeper edge in the subtree being added can
                                // constrain a direct package before we visit it.
                                preferred.clone_from(hint);
                                fetch |= *authorized;
                            }
                        }
                        graph.git_package(&name, &preferred, fetch, &mut fetched)?
                    };
                    let metadata = if has_manifest {
                        Manifest::load(&path).map_err(|e| format!("{name}: {e}"))?
                    } else {
                        None
                    };
                    if let Some(m) = metadata {
                        for (child, dep) in &m.dependencies {
                            if git && !valid(dep) {
                                return Err(format!("remote library {name} cannot reference local dependency {child}"));
                            }
                            graph.require(&path, child, dep, fetch)?;
                        }
                        graph
                            .libs
                            .edges
                            .insert(name.clone(), m.dependencies.into_keys().collect());
                    }
                    graph.libs.paths.insert(name, path);
                }
                // A new requirement that excludes the selected range needs
                // a fresh pass before we follow any more stale edges.
                if graph.libs.pins.iter().any(|(name, p)| {
                    range::intersect(&graph.requests[name].source, &p.source).as_ref()
                        != Some(&p.source)
                }) {
                    retry = true;
                    break;
                }
            }
            let requirements: BTreeMap<_, _> = graph
                .requests
                .iter()
                .filter(|(_, r)| r.local.is_none())
                .map(|(n, r)| (n.clone(), r.source.clone()))
                .collect();
            for (name, pin) in &mut graph.libs.pins {
                let required = &requirements[name];
                if &pin.source != required {
                    match mode {
                        Mode::Offline => {
                            return Err(format!(
                                "{name} is not pinned for {required}, run krygo fetch"
                            ))
                        }
                        Mode::Fetch { locked: true } => {
                            return Err(format!("missing or stale lock entry for {name}"))
                        }
                        // Removing a constraint can widen a range. Keep the
                        // verified revision when it already satisfies it.
                        Mode::Edit(_) if !retry && !graph.requests[name].fetch => {
                            pin.source.clone_from(required)
                        }
                        _ => retry = true,
                    }
                }
            }
            if !retry {
                graph.libs.validate(&manifest.dependencies)?;
                return Ok(graph.libs);
            }
            hints = requirements
                .into_iter()
                .map(|(name, source)| {
                    let fetch = graph.requests[&name].fetch;
                    (name, (source, fetch))
                })
                .collect();
        }
        Err("dependency requirements did not converge after 32 passes".into())
    }

    fn require(&mut self, parent: &Path, name: &str, source: &str, fetch: bool) -> Result<()> {
        let local = if let Some(host) = origin(source) {
            if !self.origins.contains(host) {
                return Err(format!("undeclared Git origin {host} for {name}. Declare the dependency in the root manifest"));
            }
            None
        } else {
            Some(parent.join(source))
        };
        if let Some(existing) = self.requests.get_mut(name) {
            let merged = match (&existing.local, &local) {
                (Some(a), Some(b)) if a == b => Some(existing.source.clone()),
                (None, None) => range::intersect(&existing.source, source),
                _ => None,
            };
            existing.source = merged.ok_or_else(|| {
                format!(
                    "conflicting sources for dependency '{name}': {} and {source}",
                    existing.source
                )
            })?;
            existing.fetch |= fetch;
            return Ok(());
        }
        if self.requests.len() >= 128 {
            return Err("dependency graph exceeds 128 packages".into());
        }
        self.requests.insert(
            name.into(),
            Request {
                source: source.into(),
                local,
                fetch,
            },
        );
        Ok(())
    }

    fn git_package(
        &mut self,
        name: &str,
        source: &str,
        allow_fetch: bool,
        fetched: &mut Pins,
    ) -> Result<PathBuf> {
        let refresh = match self.mode {
            Mode::Update(only) => only.map_or(true, |target| target == name),
            _ => false,
        };
        let pin = fetched
            .get(name)
            .filter(|p| p.source == source)
            .or_else(|| {
                self.old
                    .get(name)
                    .filter(|p| p.source == source && !refresh)
            });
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
            fetched.insert(name.into(), p.clone());
            (p, folder)
        };
        self.libs.pins.insert(name.into(), resolved);
        Ok(path)
    }
}

impl Libraries {
    pub fn tree(&self, manifest: &Manifest, json: bool) {
        use crate::json_string as quote;
        let names = |items: &[String]| items.iter().map(|s| quote(s)).collect::<Vec<_>>().join(",");
        let direct: Vec<_> = manifest.dependencies.keys().cloned().collect();
        if json {
            print!(
                "{{\"name\":{},\"dependencies\":[{}],\"packages\":[",
                quote(&manifest.name),
                names(&direct)
            );
        } else if direct.is_empty() {
            println!("{} {}", manifest.name, manifest.version);
        } else {
            println!(
                "{} {} -> {}",
                manifest.name,
                manifest.version,
                direct.join(", ")
            );
        }
        for (i, name) in self.paths.keys().enumerate() {
            let children = self.edges.get(name).map_or(&[][..], Vec::as_slice);
            let pin = self.pins.get(name);
            if json {
                let (source, commit) = pin.map_or_else(
                    || ("null".into(), "null".into()),
                    |p| (quote(&p.source), quote(&p.commit)),
                );
                print!("{}{{\"name\":{},\"source\":{source},\"commit\":{commit},\"dependencies\":[{}]}}",
                    if i == 0 { "" } else { "," },
                    quote(name),
                    names(children)
                );
            } else {
                let label = pin.map_or_else(
                    || "local".into(),
                    |p| format!("{} @ {}", p.source, p.commit),
                );
                print!("{name} [{label}]");
                if !children.is_empty() {
                    print!(" -> {}", children.join(", "));
                }
                println!();
            }
        }
        if json {
            println!("]}}");
        }
    }

    // Breadth-first discovery alone cannot detect cycles or bound the
    // longest path when a package is reachable by several routes.
    fn validate(&self, roots: &BTreeMap<String, String>) -> Result<()> {
        let mut heights = BTreeMap::new();
        for name in roots.keys() {
            self.height(name, &mut vec![], &mut heights)?;
        }
        Ok(())
    }

    fn height<'a>(
        &'a self,
        name: &'a str,
        path: &mut Vec<&'a str>,
        heights: &mut BTreeMap<&'a str, usize>,
    ) -> Result<usize> {
        if let Some(&height) = heights.get(name) {
            return Ok(height);
        }
        if path.contains(&name) {
            return Err(format!(
                "cyclic dependency: {} -> {name}",
                path.join(" -> ")
            ));
        }
        if path.len() >= 32 {
            return Err("dependency graph exceeds 32 levels".into());
        }
        path.push(name);
        let mut height = 1;
        for child in self.edges.get(name).into_iter().flatten() {
            height = height.max(1 + self.height(child, path, heights)?);
        }
        path.pop();
        if height > 32 {
            return Err("dependency graph exceeds 32 levels".into());
        }
        heights.insert(name, height);
        Ok(height)
    }
}

pub fn installed(root: &Path, manifest: &Manifest) -> Result<Libraries> {
    let old = read_pins(root)?;
    Resolver::build(root, manifest, Mode::Offline, &old)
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

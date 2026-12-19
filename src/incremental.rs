//! Explicit, trusted build directories only. A filename is a lookup hint.
//! Match the entire codegen key and detect damaged entries before reuse.
use super::{env, fs, io, path_error, OpenOptions, Path, PathBuf, Result};
use krygo::CodeCache;
use sha2::{Digest, Sha256};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;

fn hash(data: &[u8]) -> u64 {
    let mut state = DefaultHasher::new();
    data.hash(&mut state);
    state.finish()
}
#[derive(Default)]
pub struct Cache {
    root: Option<PathBuf>,
    hits: usize,
    rebuilt: usize,
    failure: Option<String>,
}
impl Cache {
    pub fn open(path: Option<&Path>, checking: bool) -> Result<Self> {
        let Some(path) = path else {
            return Ok(Self::default());
        };
        if path.as_os_str().is_empty() || path.is_symlink() {
            return Err("expected a trusted cache directory without symlinks".into());
        }
        let root = if checking {
            path.join(concat!("check-", env!("KRYGO_CHECK_ID")))
        } else {
            // Generated code is tied to the exact compiler binary.
            let exe = env::current_exe().map_err(|e| e.to_string())?;
            let fingerprint = hash(&fs::read(&exe).map_err(|e| path_error(&exe, e))?);
            path.join(format!("krygo-{fingerprint:016x}"))
        };
        if root.is_symlink() {
            return Err("invalid cache directory".into());
        }
        fs::create_dir_all(&root).map_err(|e| path_error(&root, e))?;
        Ok(Self {
            root: Some(root.canonicalize().map_err(|e| path_error(&root, e))?),
            ..Self::default()
        })
    }
    fn entry(&self, key: &[u8]) -> PathBuf {
        self.root
            .as_ref()
            .unwrap()
            .join(format!("{:016x}.kgc", hash(key)))
    }
    pub fn rust_dir(&self) -> Option<PathBuf> {
        self.root.as_ref().map(|dir| dir.join("rust"))
    }
    pub fn finish(self) -> Result<()> {
        if let Some(e) = self.failure {
            return Err(e);
        }
        if self.root.is_some() {
            eprintln!(
                "incremental: {} reused, {} compiled",
                self.hits, self.rebuilt
            );
        }
        Ok(())
    }
}
impl krygo::CodeCache for Cache {
    fn enabled(&self) -> bool {
        self.root.is_some()
    }
    fn read(&mut self, key: &[u8]) -> Option<Vec<u8>> {
        let path = self.entry(key);
        let meta = path.symlink_metadata().ok()?;
        if !meta.is_file() || meta.len() > 64 * 1024 * 1024 {
            return None;
        }
        let data = fs::read(path).ok()?;
        let stored = u64::from_le_bytes(data.get(..8)?.try_into().ok()?);
        if stored != hash(&data[8..]) || data.get(8..16)? != (key.len() as u64).to_le_bytes() {
            return None;
        }
        let code = data[16..].strip_prefix(key)?;
        if code.is_empty() {
            return None;
        }
        self.hits += 1;
        Some(code.to_vec())
    }
    fn write(&mut self, key: &[u8], bytes: &[u8]) {
        self.rebuilt += 1;
        let dest = self.entry(key);
        let tmp = dest.with_extension(format!("{}.tmp", std::process::id()));
        let mut data = (key.len() as u64).to_le_bytes().to_vec();
        data.extend(key);
        data.extend(bytes);
        let write = || -> io::Result<()> {
            let mut writer = OpenOptions::new().create_new(true).write(true).open(&tmp)?;
            let saved = writer
                .write_all(&hash(&data).to_le_bytes())
                .and_then(|_| writer.write_all(&data));
            drop(writer);
            if let Err(e) = saved.and_then(|_| fs::rename(&tmp, &dest)) {
                let _ = fs::remove_file(&tmp);
                return Err(e);
            }
            Ok(())
        };
        if let Err(e) = write() {
            self.failure = Some(path_error(&dest, e));
        }
    }
}

// A successful check applies only to identical input bytes and the same
// namespace. Resolve every logical import again, including package aliases.
// A changed input falls back to the normal front end and diagnostics.
fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

impl Cache {
    pub fn check_key(&self, file: &Path, packages: &[String]) -> Option<Vec<u8>> {
        self.enabled()
            .then(|| format!("check-1 {file:?} {packages:?}").into_bytes())
    }

    pub fn fresh(&mut self, key: &[u8], source: &str, project: &super::manifest::Project) -> bool {
        let Some(entry) = self.read(key) else {
            return false;
        };
        let Ok(text) = std::str::from_utf8(&entry) else {
            return false;
        };
        let mut lines = text.lines();
        if lines.next() != Some(&digest(source.as_bytes())) {
            return false;
        }
        lines.all(|line| {
            let Some((name, expected)) = line.split_once('\t') else {
                return false;
            };
            if !name.split("::").all(krygo::is_identifier) {
                return false;
            }
            project
                .module(name)
                .ok()
                .and_then(|p| fs::read(p).ok())
                .is_some_and(|data| digest(&data) == expected)
        })
    }

    pub fn save_check(
        &mut self,
        key: &[u8],
        source: &str,
        imports: &[(PathBuf, String, String)],
    ) -> Result<()> {
        let mut record = digest(source.as_bytes());
        for (_, text, name) in imports {
            record.push_str(&format!("\n{name}\t{}", digest(text.as_bytes())));
        }
        self.write(key, record.as_bytes());
        if let Some(e) = self.failure.take() {
            return Err(e);
        }
        eprintln!("incremental check: checked");
        Ok(())
    }
}

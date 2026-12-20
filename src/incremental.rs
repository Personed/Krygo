//! Explicit, trusted build directories only. A filename is a lookup hint.
//! Match the entire codegen key and detect damaged entries before reuse.
use super::{env, fs, io, path_error, OpenOptions, Path, PathBuf, Result};
use krygo::CodeCache;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Read, Write};
// Warm checks can authenticate the small graph directory independently of
// the full table. A changed body still requires a verified complete record.
const PAGE: usize = 8192;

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

impl Cache {
    pub fn check_record(
        &self,
        key: &[u8],
        mut unchanged: impl FnMut(&[u8]) -> bool,
    ) -> Option<Vec<u8>> {
        let path = self.entry(key);
        let meta = path.symlink_metadata().ok()?;
        if !meta.is_file() || meta.len() > 64 * 1024 * 1024 {
            return None;
        }
        let mut reader = fs::File::open(path).ok()?.take(meta.len());
        let mut data = vec![0; PAGE.min(meta.len() as usize)];
        reader.read_exact(&mut data).ok()?;
        let start = 16 + key.len();
        if data.get(8..16)? != (key.len() as u64).to_le_bytes() || data.get(16..start)? != key {
            return None;
        }
        let contents = data.get(start + 8..)?;
        let digest = u64::from_le_bytes(data.get(start..start + 8)?.try_into().ok()?);
        if hash(contents) != digest {
            return None;
        }
        if unchanged(contents) {
            return Some(Vec::new());
        }
        data.reserve(meta.len() as usize - data.len());
        reader.read_to_end(&mut data).ok()?;
        if data.len() as u64 != meta.len() || data[..8] != hash(&data[8..]).to_le_bytes() {
            return None;
        }
        data.drain(..start + 8);
        Some(data)
    }
    pub fn save_check(&mut self, key: &[u8], update: krygo::CheckUpdate) -> Result<()> {
        match update {
            krygo::CheckUpdate::Reused => eprintln!("incremental check: reused"),
            krygo::CheckUpdate::Checked {
                record,
                checked,
                bodies,
                reused,
            } => {
                if env::var_os("KRYGO_CHECK_STATS").is_some() {
                    eprintln!("checked bodies: {bodies}");
                }
                let length = PAGE.saturating_sub(24 + key.len()).min(record.len());
                let mut payload = Vec::with_capacity(8 + record.len());
                payload.extend_from_slice(&hash(&record[..length]).to_le_bytes());
                payload.extend_from_slice(&record);
                self.write(key, &payload);
                if let Some(e) = self.failure.take() {
                    return Err(e);
                }
                if reused == 0 {
                    eprintln!("incremental check: checked");
                } else {
                    eprintln!("incremental check: checked {checked}, reused {reused}");
                }
            }
        }
        Ok(())
    }
}

// Keep failures separate from the last successful table. Re-resolve every
// logical import first, including package roots and symlink boundaries.
// Store logical import names followed by a digest of the resolved paths
// and source texts. No absolute paths need to be decoded from the cache.
fn observe(hash: &mut sha2::Sha256, path: &Path, text: &str) {
    use sha2::Digest;
    for data in [path.as_os_str().as_encoded_bytes(), text.as_bytes()] {
        hash.update((data.len() as u64).to_le_bytes());
        hash.update(data);
    }
}
impl Cache {
    pub fn diagnostic(
        &mut self,
        key: &[u8],
        project: &super::manifest::Project,
        source: &str,
    ) -> Option<String> {
        use sha2::Digest;
        let data = self.read(key)?;
        let saved = data.get(..32)?;
        let (names, output) = std::str::from_utf8(data.get(32..)?)
            .ok()?
            .split_once('\0')?;
        let mut digest = sha2::Sha256::new();
        observe(&mut digest, &project.entry, source);
        for name in names.lines() {
            if !name.split("::").all(krygo::is_identifier) {
                return None;
            }
            let path = project.module(name).ok()?;
            observe(&mut digest, &path, &fs::read_to_string(&path).ok()?);
        }
        (digest.finalize()[..] == *saved).then(|| output.to_owned())
    }
    pub fn remember(
        &mut self,
        key: &[u8],
        file: &Path,
        source: &str,
        names: Vec<String>,
        imports: &[(PathBuf, String)],
        output: &str,
    ) {
        use sha2::Digest;
        let mut digest = sha2::Sha256::new();
        observe(&mut digest, file, source);
        for (path, text) in imports {
            observe(&mut digest, path, text);
        }
        let mut data = digest.finalize().to_vec();
        data.extend_from_slice(names.join("\n").as_bytes());
        data.push(0);
        data.extend_from_slice(output.as_bytes());
        self.write(key, &data);
    }
}

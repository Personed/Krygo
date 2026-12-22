fn linked(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Includes junctions and other reparse points.
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        meta.is_symlink()
    }
}

impl Runtime {
    fn file_path(&self, name: &str, write: bool) -> Result<(PathBuf, Option<u64>), String> {
        let root = if write {
            self.write_root
                .as_ref()
                .ok_or("FileWrite denied: pass --allow-write DIR")?
        } else {
            self.read_root
                .as_ref()
                .ok_or("FileRead denied: pass --allow-read DIR")?
        };
        let mut path = root.clone();
        let mut size = None;
        let mut components = name.split('/').peekable();
        while let Some(piece) = components.next() {
            if !valid_segment(piece, cfg!(windows)) {
                return Err("expected a relative file path without traversal".into());
            }
            path.push(piece);
            let last = components.peek().is_none();
            match std::fs::symlink_metadata(&path) {
                Ok(meta) if linked(&meta) => return Err("links are not allowed".into()),
                Ok(meta) if last && !meta.is_file() => return Err("expected a regular file".into()),
                Ok(meta) if !last && !meta.is_dir() => return Err("expected a directory".into()),
                Ok(meta) if last => size = Some(meta.len()),
                Ok(_) => {}
                Err(e) if last && e.kind() == io::ErrorKind::NotFound => return Ok((path, None)),
                Err(e) => return Err(e.to_string()),
            }
        }
        let physical = path.canonicalize().map_err(|e| e.to_string())?;
        if !physical.starts_with(root) || self.recording.as_ref() == Some(&physical) {
            return Err("file is outside the grant or is the active recording".into());
        }
        Ok((path, size))
    }
    fn read_file(&self, name: &str) -> Result<Vec<u8>, String> {
        let (path, size) = self.file_path(name, false)?;
        // Reuse the size from the grant check as a bounded capacity hint.
        // A file can change after that check. Always enforce the read limit.
        let hint = size.unwrap_or(0).min(MAX_BYTES as u64) as usize;
        let mut bytes = Vec::with_capacity(hint + 1);
        File::open(path)
            .and_then(|f| f.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes))
            .map_err(|e| e.to_string())?;
        if bytes.len() > MAX_BYTES {
            return Err("file exceeds 1 MiB".into());
        }
        Ok(bytes)
    }
    fn fs_read(&self, name: String) -> Result<String, String> {
        self.exchange("fs.read", &[&name], || {
            String::from_utf8(self.read_file(&name)?).map_err(|_| "expected UTF-8 file".into())
        })
    }
    fn fs_exists(&self, name: String) -> Result<bool, String> {
        let status = self.exchange("fs.exists", &[&name], || {
            self.file_path(&name, false)
                .map(|(_, size)| size.is_some().to_string())
        })?;
        status
            .parse()
            .map_err(|_| fail("invalid fs.exists trace result"))
    }
    fn fs_create(&self, name: String, data: String) -> Result<i64, String> {
        self.store_file("fs.create", &name, data.as_bytes(), &data)
    }
    fn fs_write(&self, name: String, data: String) -> Result<i64, String> {
        self.store_file("fs.write", &name, data.as_bytes(), &data)
    }
    fn store_file(
        &self,
        kind: &str,
        name: &str,
        data: &[u8],
        payload: &str,
    ) -> Result<i64, String> {
        if data.len() > MAX_BYTES {
            return Err("file exceeds 1 MiB".into());
        }
        let exclusive = kind == "fs.create";
        let acknowledgment = self.exchange(kind, &[name, payload], || {
            let (path, size) = self.file_path(name, true)?;
            if exclusive && size.is_some() {
                return Err("file already exists".into());
            }
            save_file(&path, data, exclusive).map_err(|e| e.to_string())?;
            Ok(String::new())
        })?;
        if !acknowledgment.is_empty() {
            fail(format!("invalid {kind} trace result"))
        }
        Ok(data.len() as i64)
    }
}

// Stage replacements next to the destination. A failed write never truncates
// the previous version. create_new also prevents following an existing link.
fn save_file(path: &Path, data: &[u8], exclusive: bool) -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temp = if exclusive {
        path.to_owned()
    } else {
        path.with_file_name(format!(".krygo-{}-{stamp}.tmp", std::process::id()))
    };
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temp)?;
    let result = file.write_all(data).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| {
        if exclusive {
            Ok(())
        } else {
            std::fs::rename(&temp, path)
        }
    });
    if result.is_err() {
        let _ = std::fs::remove_file(temp);
    }
    result
}

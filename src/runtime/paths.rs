fn valid_segment(s: &str, windows: bool) -> bool {
    if s.is_empty()
        || s.ends_with(['.', ' '])
        || s.contains(['\\', ':'])
        || s.chars().any(char::is_control)
    {
        return false;
    }
    if windows {
        if s.contains(['<', '>', '"', '|', '?', '*']) {
            return false;
        }
        let base = s.split('.').next().unwrap().trim_end().to_uppercase();
        let port = base
            .strip_prefix("COM")
            .or_else(|| base.strip_prefix("LPT"));
        if matches!(
            base.as_str(),
            "CON" | "AUX" | "NUL" | "PRN" | "CONIN$" | "CONOUT$"
        ) || port.is_some_and(|n| {
            matches!(
                n,
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        }) {
            return false;
        }
    }
    true
}

// Normalize relative path components lexically with identical rules on
// every host. File I/O still checks the resolved path against its grant.
fn relative_path<'a>(parts: &[&'a str]) -> Result<Vec<&'a str>, String> {
    let mut path = Vec::new();
    for part in parts {
        if part.starts_with(['/', '\\']) {
            return Err("expected a relative path".into());
        }
        for piece in part.split(['/', '\\']) {
            match piece {
                "" | "." => continue,
                ".." => {
                    path.pop().ok_or("path escapes root")?;
                }
                _ if valid_segment(piece, true) => path.push(piece),
                _ => return Err("invalid portable path component".into()),
            }
        }
    }
    Ok(path)
}

fn path_string(parts: &[&str]) -> String {
    if parts.is_empty() {
        ".".into()
    } else {
        parts.join("/")
    }
}

impl Runtime {
    fn path_normalize(&self, name: &str) -> Result<String, String> {
        Ok(path_string(&relative_path(&[name])?))
    }
    fn path_join(&self, left: &str, right: &str) -> Result<String, String> {
        Ok(path_string(&relative_path(&[left, right])?))
    }
    fn path_parent(&self, name: &str) -> Option<String> {
        let mut parts = relative_path(&[name]).ok()?;
        parts.pop()?;
        Some(path_string(&parts))
    }
    fn path_file_name(&self, name: &str) -> Option<String> {
        Some(relative_path(&[name]).ok()?.last()?.to_string())
    }
    fn path_extension(&self, name: &str) -> Option<String> {
        let parts = relative_path(&[name]).ok()?;
        let (stem, ext) = parts.last()?.rsplit_once('.')?;
        (!stem.is_empty()).then(|| ext.to_owned())
    }
}

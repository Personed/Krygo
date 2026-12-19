// Require an exact origin, including the scheme and any explicit port.
// Only DNS names and IPv4 are accepted. Keep the transport's URL grammar
// small so that its authority cannot be reinterpreted as user information.
fn http_origin(url: &str) -> Option<&str> {
    if url.len() > 8192
        || url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '\\' | '#'))
    {
        return None;
    }
    let (scheme, rest) = url.split_once("://")?;
    if !matches!(scheme, "http" | "https") {
        return None;
    }
    let authority = rest.split(['/', '?']).next()?;
    let host = if let Some((host, port)) = authority.split_once(':') {
        if !port.bytes().all(|c| c.is_ascii_digit()) || port.parse::<u16>().ok()? == 0 {
            return None;
        }
        host
    } else {
        authority
    };
    if host.len() > 253
        || !host.split('.').all(|s| {
            !s.is_empty()
                && s.len() <= 63
                && !s.starts_with('-')
                && !s.ends_with('-')
                && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return None;
    }
    Some(&url[..scheme.len() + 3 + authority.len()])
}

impl Runtime {
    fn http_get(&self, url: String) -> Result<Data_HttpResponse, String> {
        self.request(&url, None)
    }
    fn http_post(&self, url: String, body: String) -> Result<Data_HttpResponse, String> {
        self.request(&url, Some(&body))
    }
    fn request(&self, url: &str, body: Option<&str>) -> Result<Data_HttpResponse, String> {
        if url.len() > 8192 || body.is_some_and(|s| s.len() > MAX_BYTES) {
            return Err("HTTP request too large".into());
        }
        let kind = if body.is_some() {
            "http.post"
        } else {
            "http.get"
        };
        let value = self.exchange(kind, &[url, body.unwrap_or("")], || {
            let origin = http_origin(url).ok_or("invalid HTTP URL")?;
            if !self.origins.iter().any(|allowed| allowed == origin) {
                return Err("Network denied: pass --allow-net ORIGIN".into());
            }
            http_transfer(url, body)
        })?;
        let (text, code) = value.rsplit_once('\n').ok_or("missing HTTP status")?;
        let status = code
            .parse::<i64>()
            .ok()
            .filter(|v| (100..=599).contains(v))
            .ok_or("invalid HTTP status")?;
        if text.len() > MAX_BYTES {
            return Err("HTTP response exceeds 1 MiB".into());
        }
        Ok(Data_HttpResponse {
            field_status: status,
            field_body: text.to_owned(),
        })
    }
}

// Use the platform curl for HTTPS, certificate verification and timeouts.
// No shell, redirects, user configuration, glob expansion or proxy routing.
fn http_transfer(url: &str, body: Option<&str>) -> Result<String, String> {
    use std::process::{Command, Stdio};
    #[cfg(windows)]
    let curl = PathBuf::from(std::env::var_os("SystemRoot").ok_or("missing SystemRoot")?)
        .join("System32")
        .join("curl.exe");
    #[cfg(not(windows))]
    let curl = "curl";
    let mut cmd = Command::new(curl);
    cmd.args([
        "-q",
        "--silent",
        "--globoff",
        "--proto",
        "=http,https",
        "--noproxy",
        "*",
        "--connect-timeout",
        "5",
        "--max-time",
        "15",
        "--max-filesize",
        "1048576",
        "--write-out",
        "\\n%{http_code}",
        "--url",
        url,
    ]);
    if body.is_some() {
        cmd.args([
            "--header",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
        ])
        .stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("HTTP requires curl: {e}"))?;
    let sender = body.map(|s| {
        let data = s.to_owned();
        let mut stdin = child.stdin.take().unwrap();
        std::thread::spawn(move || stdin.write_all(data.as_bytes()))
    });
    let mut output = Vec::new();
    // Include room for the separator and three status digits. Read one
    // extra byte to catch oversized chunked bodies even with older curl.
    let read = child
        .stdout
        .take()
        .unwrap()
        .take(MAX_BYTES as u64 + 5)
        .read_to_end(&mut output);
    if output.len() > MAX_BYTES + 4 || read.is_err() {
        let _ = child.kill();
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if let Some(writer) = sender {
        let _ = writer.join();
    }
    read.map_err(|e| e.to_string())?;
    if output.len() > MAX_BYTES + 4 || status.code() == Some(63) {
        return Err("HTTP response exceeds 1 MiB".into());
    }
    if !status.success() {
        return Err(format!("HTTP transport failed ({status})"));
    }
    String::from_utf8(output).map_err(|_| "expected UTF-8 response".into())
}

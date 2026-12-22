// Share the exact authority grammar between URL inspection and outbound
// requests. Permissions separately validate the entire origin argument.
fn request_origin(url: &str) -> Option<&str> {
    if url.len() > 8192
        || url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '\\' | '#'))
    {
        return None;
    }
    let start = url.find("://")? + 3;
    let end = url[start..]
        .find(['/', '?'])
        .map_or(url.len(), |i| start + i);
    http_origin(&url[..end])
}

// Split only the same HTTP(S) origins accepted by the runtime. Components
// remain escaped until the caller explicitly requests decoding.
fn url_parts(value: &str) -> Result<(&str, &str, &str), String> {
    let origin = request_origin(value).ok_or("invalid HTTP URL")?;
    let tail = &value[origin.len()..];
    let (path, query) = tail.split_once('?').unwrap_or((tail, ""));
    Ok((origin, if path.is_empty() { "/" } else { path }, query))
}

impl Runtime {
    fn url_origin(&self, value: &str) -> Result<String, String> {
        Ok(url_parts(value)?.0.into())
    }

    fn url_path(&self, value: &str) -> Result<String, String> {
        Ok(url_parts(value)?.1.into())
    }

    fn url_query(&self, value: &str) -> Result<String, String> {
        Ok(url_parts(value)?.2.into())
    }

    fn url_encode(&self, value: &str) -> String {
        let mut output = String::with_capacity(value.len());
        for c in value.bytes() {
            if c.is_ascii_alphanumeric() || b"-._~".contains(&c) {
                output.push(c as char);
            } else {
                write!(output, "%{c:02X}").unwrap();
            }
        }
        output
    }

    fn url_decode(&self, value: &str) -> Result<String, String> {
        let mut output = Vec::with_capacity(value.len());
        let mut bytes = value.bytes();
        let digit = |b: Option<u8>| {
            b.and_then(|c| (c as char).to_digit(16))
                .ok_or("invalid percent escape")
        };
        while let Some(c) = bytes.next() {
            output.push(if c == b'%' {
                ((digit(bytes.next())? << 4) | digit(bytes.next())?) as u8
            } else {
                c
            });
        }
        String::from_utf8(output).map_err(|_| "expected UTF-8 after percent decoding".into())
    }
}

// Native HTTP/1.x server. One bounded request per connection. Parsing the
// same saved frame during replay keeps handler changes observable offline.
use std::collections::BTreeMap;
use std::net::{SocketAddr, TcpListener};

const HEADER_LIMIT: usize = 16 * 1024;

fn http_token(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}
fn header_value(s: &str) -> bool {
    s.bytes().all(|b| b == b'\t' || (32..=126).contains(&b))
}

fn request_head(head: &str) -> Result<(Data_HttpRequest, usize), u16> {
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or("").split(' ');
    let (Some(method), Some(target), Some(version), None) =
        (first.next(), first.next(), first.next(), first.next())
    else {
        return Err(400);
    };
    if !http_token(method)
        || !target.starts_with('/')
        || target.contains('#')
        || !target.bytes().all(|b| b.is_ascii_graphic())
    {
        return Err(400);
    }
    if !matches!(version, "HTTP/1.1" | "HTTP/1.0") {
        return Err(505);
    }
    let mut headers = BTreeMap::new();
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(400u16)?;
        if !http_token(name) || !header_value(value) {
            return Err(400);
        }
        let key = name.to_ascii_lowercase();
        if headers.insert(key, value.trim().to_owned()).is_some() {
            return Err(400);
        }
    }
    if version == "HTTP/1.1" && !headers.get("host").is_some_and(|s| !s.is_empty()) {
        return Err(400);
    }
    if headers.contains_key("transfer-encoding") {
        return Err(400);
    }
    if headers.contains_key("expect") {
        return Err(417);
    }
    let length = match headers.get("content-length") {
        None => 0,
        Some(s) if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => {
            s.parse::<usize>().map_err(|_| 413u16)?
        }
        _ => return Err(400),
    };
    if length > MAX_BYTES {
        return Err(413);
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    Ok((
        Data_HttpRequest {
            field_method: method.into(),
            field_path: path.into(),
            field_query: query.into(),
            field_headers: headers,
            field_body: String::new(),
        },
        length,
    ))
}

fn receive_frame(
    stream: &mut Connection,
    spare: String,
) -> Result<(String, Data_HttpRequest), u16> {
    let mut buf = spare.into_bytes();
    buf.clear();
    let mut required = None;
    loop {
        let mut chunk = [0u8; 4096];
        let n = stream.read(&mut chunk).map_err(|e| match e.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => 408u16,
            _ => 400,
        })?;
        if n == 0 {
            return Err(400);
        }
        let offset = buf.len().saturating_sub(3);
        buf.extend_from_slice(&chunk[..n]);
        if required.is_none() {
            if let Some(i) = buf[offset..].windows(4).position(|w| w == b"\r\n\r\n") {
                let end = offset + i;
                if end + 4 > HEADER_LIMIT {
                    return Err(431);
                }
                let head = std::str::from_utf8(&buf[..end]).map_err(|_| 400u16)?;
                let (req, length) = request_head(head)?;
                required = Some((req, end + 4, end + 4 + length));
            } else if buf.len() >= HEADER_LIMIT {
                return Err(431);
            }
        }
        if let Some((mut req, start, size)) = required {
            if buf.len() >= size {
                buf.truncate(size);
                let data = String::from_utf8(buf).map_err(|_| 400u16)?;
                req.field_body = data[start..].to_owned();
                return Ok((data, req));
            }
            required = Some((req, start, size));
        }
    }
}

fn parse_frame(data: &str) -> Result<Data_HttpRequest, String> {
    let (head, body) = data
        .split_once("\r\n\r\n")
        .ok_or("invalid HTTP frame in trace")?;
    let (mut req, length) = request_head(head).map_err(|_| "invalid HTTP request in trace")?;
    if head.len() + 4 > HEADER_LIMIT || body.len() != length {
        return Err("inconsistent HTTP frame length".into());
    }
    req.field_body = body.into();
    Ok(req)
}

fn reply(status: i64, content_type: &str, body: String) -> Data_HttpReply {
    Data_HttpReply {
        field_status: status,
        field_body: body,
        field_headers: BTreeMap::from([("Content-Type".into(), content_type.into())]),
    }
}
impl From<Data_HttpResponse> for Data_HttpReply {
    fn from(r: Data_HttpResponse) -> Self {
        reply(r.field_status, "text/plain; charset=utf-8", r.field_body)
    }
}
fn reason(code: i64) -> &'static str {
    match code {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        409 => "Conflict",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        417 => "Expectation Failed",
        422 => "Unprocessable Content",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        505 => "HTTP Version Not Supported",
        _ => "Response",
    }
}
fn wire_reply(out: &mut String, resp: Data_HttpReply, head: bool) -> Option<()> {
    let status = resp.field_status;
    if !(200..=599).contains(&status) || resp.field_body.len() > MAX_BYTES {
        return None;
    }
    // A single header cannot collide with another spelling of itself.
    // Still reject transport-controlled names and invalid bytes on every path.
    let multiple = resp.field_headers.len() > 1;
    let mut seen = std::collections::BTreeSet::new();
    let empty = matches!(status, 204 | 304);
    let payload = if empty || head {
        0
    } else {
        resp.field_body.len()
    };
    // Clear the previous request or a partially formatted invalid reply.
    out.clear();
    out.reserve(128 + payload);
    write!(
        out,
        "HTTP/1.1 {status} {}\r\nConnection: close\r\n",
        reason(status)
    )
    .unwrap();
    for (name, value) in resp.field_headers {
        if !http_token(&name)
            || !header_value(&value)
            || [
                "connection",
                "content-length",
                "transfer-encoding",
                "trailer",
                "upgrade",
            ]
            .iter()
            .any(|reserved| name.eq_ignore_ascii_case(reserved))
            || (multiple && !seen.insert(name.to_ascii_lowercase()))
        {
            return None;
        }
        write!(out, "{name}: {value}\r\n").unwrap();
        if out.len() > HEADER_LIMIT {
            return None;
        }
    }
    if !empty {
        write!(out, "Content-Length: {}\r\n", resp.field_body.len()).unwrap()
    }
    out.push_str("\r\n");
    if out.len() > HEADER_LIMIT {
        return None;
    }
    if !empty && !head {
        out.push_str(&resp.field_body)
    }
    Some(())
}

impl Runtime {
    fn http_text(&self, status: i64, body: String) -> Data_HttpReply {
        reply(status, "text/plain; charset=utf-8", body)
    }
    fn http_html(&self, status: i64, body: String) -> Data_HttpReply {
        reply(status, "text/html; charset=utf-8", body)
    }
    fn http_json(&self, status: i64, body: String) -> Data_HttpReply {
        reply(status, "application/json", body)
    }
    fn serve(
        &self,
        addr: String,
        limit: i64,
        handler: fn(&Runtime, Data_HttpRequest) -> Data_HttpReply,
    ) -> Result<i64, String> {
        if limit < 0 {
            return Err("expected a non-negative request count".into());
        }
        let mut socket = None;
        self.exchange("server.bind", &[&addr, &limit.to_string()], || {
            let address = addr.parse::<SocketAddr>().map_err(|_| "expected IP:PORT")?;
            if !self.listeners.contains(&address) {
                return Err("Listen denied: pass --allow-listen IP:PORT".into());
            }
            let listener = TcpListener::bind(address).map_err(|e| e.to_string())?;
            let local = listener.local_addr().map_err(|e| e.to_string())?;
            eprintln!("krygo: listening on {}://{local}", self.transport.scheme());
            socket = Some(listener);
            Ok(String::new())
        })?;
        // The handler owns its fields. Once the request has been recorded,
        // its allocation is free for the reply and then the next connection.
        let mut wire = String::new();
        let mut served = 0;
        while limit == 0 || served < limit {
            let mut connection = None;
            let mut parsed = None;
            let frame = self.exchange("server.request", &[], || {
                let (stream, _) = socket
                    .as_ref()
                    .unwrap()
                    .accept()
                    .map_err(|e| format!("accept: {e}"))?;
                let mut stream = self.transport.wrap(stream)?;
                let result = receive_frame(&mut stream, std::mem::take(&mut wire));
                connection = Some(stream);
                result
                    .map(|(data, req)| {
                        parsed = Some(req);
                        data
                    })
                    .map_err(|code| code.to_string())
            });
            let rejected = frame.is_err();
            let (response, head) = match frame {
                Ok(data) => {
                    // Replay skips the exchange closure. Only traces need parsing here.
                    let request = match parsed {
                        Some(req) => req,
                        None => parse_frame(&data)?,
                    };
                    wire = data;
                    let head = request.field_method == "HEAD";
                    (handler(self, request), head)
                }
                Err(message) => {
                    let Ok(code) = message.parse::<i64>() else {
                        return Err(message);
                    };
                    if !(400..=599).contains(&code) {
                        return Err("invalid server error in trace".into());
                    }
                    (self.http_text(code, reason(code).into()), false)
                }
            };
            if wire_reply(&mut wire, response, head).is_none() {
                wire_reply(&mut wire, self.http_text(500, reason(500).into()), head).unwrap();
            }
            // A disconnected client cannot stop a long-running listener.
            let _delivery = self.exchange("server.reply", &[&wire], || {
                let stream = connection.take().unwrap();
                stream
                    .send(wire.as_bytes(), rejected)
                    .map_err(|e| e.to_string())?;
                Ok(String::new())
            });
            // An exceptional upload must not pin a large buffer while idle.
            if wire.capacity() > HEADER_LIMIT {
                wire = String::new();
            }
            served += 1;
        }
        Ok(served)
    }
}

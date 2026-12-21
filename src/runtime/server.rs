// Native HTTP/1.x server. Bound each request, including persistent streams. Parsing the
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
    if let Some(coding) = headers.get("transfer-encoding") {
        if version != "HTTP/1.1"
            || !coding.eq_ignore_ascii_case("chunked")
            || headers.contains_key("content-length")
        {
            return Err(400);
        }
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
    let length = if headers.contains_key("transfer-encoding") {
        usize::MAX
    } else {
        length
    };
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

// Decode each chunk once. The cursor also bounds framing overhead.
// Reject conflicting lengths, trailers and extensions on this small server.
#[derive(Default)]
struct Chunks {
    cursor: usize,
    body: Vec<u8>,
}
impl Chunks {
    fn read(&mut self, input: &[u8]) -> Result<Option<usize>, u16> {
        loop {
            let rest = &input[self.cursor..];
            let Some(end) = rest.windows(2).position(|w| w == b"\r\n") else {
                return if rest.len() > 17 { Err(400) } else { Ok(None) };
            };
            if end == 0 || end > 16 || !rest[..end].iter().all(u8::is_ascii_hexdigit) {
                return Err(400);
            }
            let size = usize::from_str_radix(std::str::from_utf8(&rest[..end]).unwrap(), 16)
                .map_err(|_| 413u16)?;
            if size > MAX_BYTES - self.body.len()
                || self.cursor - self.body.len() + end + 4 > HEADER_LIMIT
            {
                return Err(413);
            }
            let stop = end + 2 + size;
            if rest.len() < stop + 2 {
                return Ok(None);
            }
            if &rest[stop..stop + 2] != b"\r\n" {
                return Err(400);
            }
            self.body.extend_from_slice(&rest[end + 2..stop]);
            self.cursor += stop + 2;
            if size == 0 {
                return Ok(Some(self.cursor));
            }
        }
    }
}

fn receive_frame(
    stream: &mut Connection,
    spare: String,
    carry: &mut Vec<u8>,
    extended: bool,
    idle: bool,
) -> Result<Option<(String, Data_HttpRequest)>, u16> {
    let mut buf = spare.into_bytes();
    buf.clear();
    buf.append(carry);
    let mut required = None;
    let mut offset = 0;
    let mut chunks = Chunks::default();
    loop {
        if required.is_none() {
            if let Some(i) = buf[offset..].windows(4).position(|w| w == b"\r\n\r\n") {
                let end = offset + i;
                if end + 4 > HEADER_LIMIT {
                    return Err(431);
                }
                let head = std::str::from_utf8(&buf[..end]).map_err(|_| 400u16)?;
                let (req, length) = request_head(head)?;
                if length == usize::MAX && !extended {
                    return Err(400);
                }
                required = Some((req, end + 4, length));
            } else if buf.len() >= HEADER_LIMIT {
                return Err(431);
            }
        }
        if let Some((mut req, start, length)) = required.take() {
            let chunked = length == usize::MAX;
            let size = if chunked {
                chunks.read(&buf[start..])?
            } else {
                (buf.len() - start >= length).then_some(length)
            };
            if let Some(size) = size {
                if extended {
                    carry.extend_from_slice(&buf[start + size..]);
                }
                buf.truncate(start + size);
                if chunked {
                    // Record a canonical frame, including when a chunk splits UTF-8.
                    let body = String::from_utf8(chunks.body).map_err(|_| 400u16)?;
                    buf.truncate(start);
                    if !body.is_empty() {
                        buf.extend_from_slice(format!("{:x}\r\n", body.len()).as_bytes());
                        buf.extend_from_slice(body.as_bytes());
                        buf.extend_from_slice(b"\r\n");
                    }
                    buf.extend_from_slice(b"0\r\n\r\n");
                    req.field_body = body;
                }
                let frame = String::from_utf8(buf).map_err(|_| 400u16)?;
                if !chunked {
                    req.field_body = frame[start..].to_owned()
                }
                return Ok(Some((frame, req)));
            }
            required = Some((req, start, length))
        }
        offset = buf.len().saturating_sub(3);
        let mut bytes = [0u8; 4096];
        match stream.read(&mut bytes) {
            Ok(0) | Err(_) if idle && buf.is_empty() => return Ok(None),
            Ok(0) => return Err(400),
            Ok(n) => buf.extend_from_slice(&bytes[..n]),
            Err(e) => {
                return Err(match e.kind() {
                    io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => 408,
                    _ => 400,
                })
            }
        }
    }
}
fn parse_frame(data: &str, extended: bool) -> Result<Data_HttpRequest, String> {
    let (head, body) = data
        .split_once("\r\n\r\n")
        .ok_or("invalid HTTP frame in trace")?;
    let (mut req, length) = request_head(head).map_err(|_| "invalid HTTP request in trace")?;
    if head.len() + 4 > HEADER_LIMIT {
        return Err("oversized HTTP header in trace".into());
    }
    if length == usize::MAX && extended {
        let mut chunks = Chunks::default();
        if chunks.read(body.as_bytes()).ok() != Some(Some(body.len())) {
            return Err("invalid chunks in trace".into());
        }
        req.field_body = String::from_utf8(chunks.body).map_err(|_| "invalid text in trace")?;
    } else if body.len() == length {
        req.field_body = body.into()
    } else {
        return Err("inconsistent HTTP frame length".into());
    }
    Ok(req)
}

type Route = fn(&Runtime, Data_HttpRequest) -> Data_HttpReply;
enum Handler {
    Once(Route),
    Persistent(Route),
    Stream(fn(&Runtime, &Data_HttpRequest, i64) -> String),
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
fn wire_reply(out: &mut String, resp: Data_HttpReply, head: bool, keep: bool) -> Option<()> {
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
        "HTTP/1.1 {status} {}\r\nConnection: {}\r\n",
        reason(status),
        if keep { "keep-alive" } else { "close" }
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
    fn serve(&self, addr: String, limit: i64, handler: Handler) -> Result<i64, String> {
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
        let extended = !matches!(handler, Handler::Once(_));
        let mut connection = None;
        let mut carry = Vec::new();
        while limit == 0 || served < limit {
            let mut parsed = None;
            let frame = self.exchange("server.request", &[], || loop {
                let idle = connection.is_some();
                if !idle {
                    let (stream, _) = socket
                        .as_ref()
                        .unwrap()
                        .accept()
                        .map_err(|e| format!("accept: {e}"))?;
                    connection = Some(self.transport.wrap(stream)?);
                }
                let stream = connection.as_mut().unwrap();
                if idle {
                    stream.restart()
                }
                match receive_frame(
                    stream,
                    std::mem::take(&mut wire),
                    &mut carry,
                    extended,
                    idle,
                ) {
                    Ok(Some((data, req))) => {
                        parsed = Some(req);
                        return Ok(data);
                    }
                    Ok(None) => {
                        connection = None;
                        carry.clear()
                    }
                    Err(code) => return Err(code.to_string()),
                }
            });
            let rejected = frame.is_err();
            let mut keep = false;
            let mut producer = None;
            let (response, head) = match frame {
                Ok(data) => {
                    let request = match parsed {
                        Some(req) => req,
                        None => parse_frame(&data, extended)?,
                    };
                    let head = request.field_method == "HEAD";
                    keep = extended
                        && (limit == 0 || served + 1 < limit)
                        && data
                            .lines()
                            .next()
                            .is_some_and(|s| s.ends_with(" HTTP/1.1"))
                        && !request.field_headers.get("connection").is_some_and(|s| {
                            s.split(',').any(|x| x.trim().eq_ignore_ascii_case("close"))
                        });
                    wire = data;
                    match handler {
                        Handler::Once(route) | Handler::Persistent(route) => {
                            (Some(route(self, request)), head)
                        }
                        Handler::Stream(generate) => {
                            if !head {
                                producer = Some((generate, request))
                            }
                            (None, head)
                        }
                    }
                }
                Err(message) => {
                    let Ok(code) = message.parse::<i64>() else {
                        return Err(message);
                    };
                    if !(400..=599).contains(&code) {
                        return Err("invalid server error in trace".into());
                    }
                    (Some(self.http_text(code, reason(code).into())), false)
                }
            };
            if let Some(response) = response {
                if wire_reply(&mut wire, response, head, keep).is_none() {
                    keep = false;
                    wire_reply(
                        &mut wire,
                        self.http_text(500, reason(500).into()),
                        head,
                        false,
                    )
                    .unwrap();
                }
            } else {
                wire.clear();
                write!(wire,"HTTP/1.1 200 OK\r\nConnection: {}\r\nContent-Type: text/plain; charset=utf-8\r\nTransfer-Encoding: chunked\r\n\r\n",if keep{"keep-alive"}else{"close"}).unwrap();
            }
            if let Some(stream) = connection.as_mut() {
                stream.restart()
            }
            let mut index = 0;
            let mut total = 0;
            loop {
                // Store the exact bytes and delivery outcome for each write.
                let last = producer.is_none();
                let delivered = self.exchange("server.reply", &[&wire], || {
                    if last && !keep {
                        connection.take().unwrap().send(wire.as_bytes(), rejected)
                    } else {
                        connection.as_mut().unwrap().part(wire.as_bytes())
                    }
                    .map_err(|e| e.to_string())?;
                    Ok(String::new())
                });
                if delivered.is_err() {
                    keep = false;
                    break;
                }
                let Some((generate, request)) = &producer else {
                    break;
                };
                let part = generate(self, request, index);
                wire.clear();
                if part.is_empty() {
                    wire.push_str("0\r\n\r\n");
                    producer = None;
                } else {
                    if part.len() > MAX_BYTES - total || index >= 4096 {
                        return Err("stream exceeds response limit".into());
                    }
                    total += part.len();
                    write!(wire, "{:x}\r\n{part}\r\n", part.len()).unwrap();
                    index += 1;
                }
            }
            if !keep {
                connection = None;
                carry.clear()
            }
            if wire.capacity() > HEADER_LIMIT {
                wire = String::new()
            }
            served += 1;
        }
        Ok(served)
    }
}

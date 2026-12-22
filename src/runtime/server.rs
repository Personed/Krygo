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

// NUL cannot pass header_value. Unlike an empty string, it cannot be
// confused with a value supplied by this request.
const UNUSED_HEADER: &str = "\0";

#[derive(Default)]
struct RequestBuffers {
    method: String,
    path: String,
    query: String,
    body: String,
    key: String,
    headers: BTreeMap<String, String>,
}
impl RequestBuffers {
    fn recycle(&mut self, request: Data_HttpRequest) {
        if request.field_method.capacity() + request.field_path.capacity() <= 512 {
            self.method = request.field_method;
            self.method.clear();
            self.path = request.field_path;
            self.path.clear();
        }
        if request.field_query.capacity() <= 512 {
            self.query = request.field_query;
            self.query.clear();
        }
        if request.field_body.capacity() <= 4096 {
            self.body = request.field_body;
            self.body.clear();
        }
        let mut headers = request.field_headers;
        if headers.len() > 16 {
            return;
        }
        // Clients often reuse the same field names. Keep small tree nodes
        // in place instead of removing and reinserting every key.
        for (name, value) in &mut headers {
            if name.capacity() + value.capacity() > 512 {
                return;
            }
            value.clear();
            value.push_str(UNUSED_HEADER);
        }
        self.headers = headers;
    }
}

fn request_head(
    head: &str,
    extended: bool,
    buffers: &mut RequestBuffers,
) -> Result<(Data_HttpRequest, usize), u16> {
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
    // Classify framing headers while their lower-case names are in hand.
    // Ordinary requests need no extra tree walks to find absent fields.
    let mut host = false;
    let mut coding = None;
    let mut expect = false;
    let mut content_length = None;
    let mut headers = std::mem::take(&mut buffers.headers);
    let mut unused = headers.len();
    let mut key = std::mem::take(&mut buffers.key);
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(400u16)?;
        if !http_token(name) || !header_value(value) {
            return Err(400);
        }
        key.clear();
        key.push_str(name);
        key.make_ascii_lowercase();
        let value = value.trim();
        match key.as_str() {
            "host" => host = !value.is_empty(),
            "transfer-encoding" => coding = Some(value),
            "expect" => expect = true,
            "content-length" => content_length = Some(value),
            _ => {}
        }
        match headers.get_mut(key.as_str()) {
            Some(text) if text == UNUSED_HEADER => {
                unused -= 1;
                text.clear();
                text.push_str(value);
            }
            Some(_) => return Err(400),
            None => {
                headers.insert(std::mem::take(&mut key), value.to_owned());
            }
        }
    }
    if unused != 0 {
        headers.retain(|_, value| value != UNUSED_HEADER);
    }
    if key.capacity() <= 512 {
        key.clear();
        buffers.key = key;
    }
    if version == "HTTP/1.1" && !host {
        return Err(400);
    }
    if let Some(coding) = coding {
        if !extended
            || version != "HTTP/1.1"
            || !coding.eq_ignore_ascii_case("chunked")
            || content_length.is_some()
        {
            return Err(400);
        }
    }
    if expect {
        return Err(417);
    }
    let length = match content_length {
        None => 0,
        Some(s) if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => {
            s.parse::<usize>().map_err(|_| 413u16)?
        }
        _ => return Err(400),
    };
    if length > MAX_BYTES {
        return Err(413);
    }
    let length = if coding.is_some() { usize::MAX } else { length };
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    buffers.method.push_str(method);
    buffers.path.push_str(path);
    buffers.query.push_str(query);
    Ok((
        Data_HttpRequest {
            field_method: std::mem::take(&mut buffers.method),
            field_path: std::mem::take(&mut buffers.path),
            field_query: std::mem::take(&mut buffers.query),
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

fn read_fragment(
    stream: &mut Connection,
    bytes: &mut [u8],
    idle: bool,
) -> Result<Option<usize>, u16> {
    match stream.read(bytes) {
        Ok(0) | Err(_) if idle => Ok(None),
        Ok(0) => Err(400),
        Ok(n) => Ok(Some(n)),
        Err(e) => Err(match e.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => 408,
            _ => 400,
        }),
    }
}

fn receive_frame<const EXTENDED: bool, const BUFFERED: bool>(
    stream: &mut Connection,
    spare: String,
    carry: &mut Vec<u8>,
    buffers: &mut RequestBuffers,
    bytes: &mut [u8; 4096],
    idle: bool,
    live: bool,
) -> Result<Option<(String, Data_HttpRequest)>, u16> {
    let mut buf = spare.into_bytes();
    buf.clear();
    // A one-shot request often fits in the first socket read. Parse it
    // in place. A live handler only needs the parsed fields, while a
    // recording still needs the exact frame, including header spelling.
    if EXTENDED {
        if buf.capacity() == 0 {
            buf = std::mem::take(carry);
        } else {
            buf.append(carry);
        }
    }
    let mut initial = if !EXTENDED && live {
        read_fragment(stream, bytes, false)?.ok_or(400u16)?
    } else {
        0
    };
    let mut required = None;
    let mut offset = 0;
    let mut chunks = Chunks::default();
    loop {
        if required.is_none() {
            let input = if initial == 0 {
                &buf[..]
            } else {
                &bytes[..initial]
            };
            if let Some(i) = input[offset..].windows(4).position(|w| w == b"\r\n\r\n") {
                let end = offset + i;
                if end + 4 > HEADER_LIMIT {
                    return Err(431);
                }
                let head = std::str::from_utf8(&input[..end]).map_err(|_| 400u16)?;
                let (req, length) = request_head(head, EXTENDED, buffers)?;
                if initial != 0 && length == 0 {
                    // buf is still the empty spare. Only persistent serving
                    // and tracing inspect raw frames after parsing.
                    return Ok(Some((String::from_utf8(buf).unwrap(), req)));
                }
                required = Some((req, end + 4, length));
            } else if input.len() >= HEADER_LIMIT {
                return Err(431);
            }
            if initial != 0 {
                buf.extend_from_slice(&bytes[..initial]);
                initial = 0;
            }
        }
        if let Some((mut req, start, length)) = required.take() {
            let chunked = EXTENDED && length == usize::MAX;
            let size = if chunked {
                chunks.read(&buf[start..])?
            } else {
                (buf.len() - start >= length).then_some(length)
            };
            if let Some(size) = size {
                if EXTENDED {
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
                    req.field_body = std::mem::take(&mut buffers.body);
                    req.field_body.push_str(&frame[start..]);
                }
                return Ok(Some((frame, req)));
            }
            required = Some((req, start, length))
        }
        // A dispatcher may parse an already-buffered frame without
        // waiting on the client. A worker resumes incomplete frames.
        if BUFFERED {
            *carry = buf;
            return Ok(None);
        }
        offset = buf.len().saturating_sub(3);
        let Some(n) = read_fragment(stream, bytes, idle && buf.is_empty())? else {
            return Ok(None);
        };
        buf.extend_from_slice(&bytes[..n]);
    }
}
fn parse_frame(
    data: &str,
    extended: bool,
    buffers: &mut RequestBuffers,
) -> Result<Data_HttpRequest, String> {
    let (head, body) = data
        .split_once("\r\n\r\n")
        .ok_or("invalid HTTP frame in trace")?;
    let (mut req, length) =
        request_head(head, extended, buffers).map_err(|_| "invalid HTTP request in trace")?;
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

type Route = fn(&Runtime, &Data_HttpRequest) -> Data_HttpReply;
enum Handler {
    Once(Route),
    Persistent(Route),
    Parallel(Route),
    Stream(fn(&Runtime, &Data_HttpRequest, i64) -> String),
}
// Take ownership on construction and return only cleared, bounded storage
// after serialization. Outstanding replies keep their own headers and body.
#[derive(Default)]
struct ReplyBuffers {
    headers: Cell<BTreeMap<String, String>>,
    body: Cell<String>,
    // Control is local to the active handler. Tasks and batch workers
    // receive their own runtime, even when executed inline.
    deadline: Cell<Option<Instant>>,
    stopping: Cell<bool>,
}
impl ReplyBuffers {
    fn body(&self, text: &str) -> String {
        let mut body = self.body.take();
        body.push_str(text);
        body
    }
    fn recycle(&self, mut response: Data_HttpReply) {
        if response.field_body.capacity() <= 4096 {
            response.field_body.clear();
            self.body.set(response.field_body);
        }
        if response.field_headers.len() == 1 {
            let mut entry = response.field_headers.first_entry().unwrap();
            if entry.key() == "Content-Type"
                && entry.key().capacity() + entry.get().capacity() <= 512
            {
                entry.get_mut().clear();
                self.headers.set(response.field_headers);
            }
        }
    }
}
fn reply(
    mut headers: BTreeMap<String, String>,
    status: i64,
    content_type: &str,
    body: String,
) -> Data_HttpReply {
    if let Some(value) = headers.get_mut("Content-Type") {
        value.push_str(content_type);
    } else {
        headers.insert("Content-Type".into(), content_type.into());
    }
    Data_HttpReply {
        field_status: status,
        field_body: body,
        field_headers: headers,
    }
}
impl From<Data_HttpResponse> for Data_HttpReply {
    fn from(r: Data_HttpResponse) -> Self {
        reply(
            BTreeMap::new(),
            r.field_status,
            "text/plain; charset=utf-8",
            r.field_body,
        )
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
fn wire_reply(out: &mut String, resp: &Data_HttpReply, head: bool, keep: bool) -> Option<()> {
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
    if status == 200 {
        out.push_str("HTTP/1.1 200 OK\r\n");
    } else {
        write!(out, "HTTP/1.1 {status} {}\r\n", reason(status)).unwrap();
    }
    out.push_str(if keep {
        "Connection: keep-alive\r\n"
    } else {
        "Connection: close\r\n"
    });
    for (name, value) in &resp.field_headers {
        // Only these exact prevalidated header pairs have a literal wire
        // representation. Even a single custom value takes the checked path.
        if !multiple && name == "Content-Type" {
            let line = match value.as_str() {
                "application/json" => Some("Content-Type: application/json\r\n"),
                "text/plain; charset=utf-8" => Some("Content-Type: text/plain; charset=utf-8\r\n"),
                "text/html; charset=utf-8" => Some("Content-Type: text/html; charset=utf-8\r\n"),
                _ => None,
            };
            if let Some(line) = line {
                out.push_str(line);
                continue;
            }
        }
        if !http_token(name)
            || !header_value(value)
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
        out.push_str(name);
        out.push_str(": ");
        out.push_str(value);
        out.push_str("\r\n");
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
        reply(
            self.reply_buffers.headers.take(),
            status,
            "text/plain; charset=utf-8",
            body,
        )
    }
    fn http_html(&self, status: i64, body: String) -> Data_HttpReply {
        reply(
            self.reply_buffers.headers.take(),
            status,
            "text/html; charset=utf-8",
            body,
        )
    }
    fn http_json(&self, status: i64, body: String) -> Data_HttpReply {
        reply(
            self.reply_buffers.headers.take(),
            status,
            "application/json",
            body,
        )
    }
    fn http_cancelled(&self) -> bool {
        let value = self.event("server.cancelled", || {
            let cancelled = self.reply_buffers.stopping.get()
                || self
                    .reply_buffers
                    .deadline
                    .get()
                    .is_some_and(|end| Instant::now() >= end);
            if cancelled {
                "1".into()
            } else {
                "0".into()
            }
        });
        let cancelled = match value.as_str() {
            "1" => true,
            "0" => false,
            _ => fail("invalid cancellation flag in trace"),
        };
        self.completed();
        cancelled
    }
    fn http_shutdown(&self) -> bool {
        self.reply_buffers.deadline.get().is_some() && !self.reply_buffers.stopping.replace(true)
    }
    fn serve(
        &self,
        addr: String,
        limit: i64,
        handler: Handler,
        control: bool,
    ) -> Result<i64, String> {
        if limit < 0 {
            return Err("expected a non-negative request count".into());
        }
        let mut socket = None;
        let mut pool = None;
        let mut handler_time = Duration::from_secs(10);
        let mut stats = None;
        let live = matches!(*self.trace.borrow(), Trace::Live);
        self.exchange("server.bind", &[&addr, &limit.to_string()], || {
            let address = addr.parse::<SocketAddr>().map_err(|_| "expected IP:PORT")?;
            if !self.listeners.contains(&address) {
                return Err("Listen denied: pass --allow-listen IP:PORT".into());
            }
            let workers = http_setting("KRYGO_HTTP_WORKERS", 32)?;
            let queue = http_setting("KRYGO_HTTP_QUEUE", 1024)?;
            let idle = http_setting("KRYGO_HTTP_IDLE_TIMEOUT_MS", 300_000)?;
            let queue_ms = http_setting("KRYGO_HTTP_QUEUE_TIMEOUT_MS", 300_000)?;
            if live {
                match std::env::var_os("KRYGO_HTTP_METRICS") {
                    Some(flag) if flag == "1" => stats = Some(ServerMeasurements::start()),
                    Some(flag) if flag != "0" => {
                        return Err("KRYGO_HTTP_METRICS must be 0 or 1".into());
                    }
                    _ => {}
                }
            }
            if let Some(ms) = http_setting("KRYGO_HTTP_HANDLER_TIMEOUT_MS", 300_000)? {
                handler_time = Duration::from_millis(ms as u64);
            }
            let listener = TcpListener::bind(address).map_err(|e| e.to_string())?;
            let local = listener.local_addr().map_err(|e| e.to_string())?;
            let parallel = matches!(handler, Handler::Parallel(_));
            if parallel
                || workers.is_some()
                || queue.is_some()
                || idle.is_some()
                || queue_ms.is_some()
            {
                let default_width = if parallel {
                    std::thread::available_parallelism()
                        .map_or(2, usize::from)
                        .clamp(2, 32)
                } else {
                    1
                };
                let mut sockets = HttpPool::new(
                    listener,
                    workers.unwrap_or(default_width),
                    queue.unwrap_or(64),
                    Duration::from_millis(idle.unwrap_or(10_000) as u64),
                    &handler,
                    live,
                )
                .map_err(|e| format!("HTTP pool: {e}"))?;
                sockets.queue_time = queue_ms.map(|ms| Duration::from_millis(ms as u64));
                sockets.stats = stats.clone();
                pool = Some(sockets);
            } else {
                socket = Some(listener);
            }
            eprintln!("krygo: listening on {}://{local}", self.transport.scheme());
            Ok(String::new())
        })?;
        // Cancellation and shutdown are cooperative Clock effects. A
        // checked callback without Clock cannot observe a handler deadline.
        // Retain configuration validation, but avoid a clock read on every
        // request (especially QueryPerformanceCounter on Windows).
        let handler_time = control.then_some(handler_time);
        // Specialize framing and connection management once per listener.
        // Ordinary serve never needs a pipeline, idle reads or chunk parsing.
        let result = match handler {
            Handler::Once(_) => {
                self.serve_loop::<false>(socket, pool, limit, handler, handler_time, stats.as_ref())
            }
            _ => {
                self.serve_loop::<true>(socket, pool, limit, handler, handler_time, stats.as_ref())
            }
        };
        self.reply_buffers.deadline.set(None);
        self.reply_buffers.stopping.set(false);
        if let Some(stats) = stats {
            // Leaving serve_loop joined every worker, including the last
            // finite batch, before snapshotting the final counters.
            stats.lock().unwrap().report(true);
        }
        result
    }
    fn serve_loop<const EXTENDED: bool>(
        &self,
        socket: Option<TcpListener>,
        mut pool: Option<HttpPool>,
        limit: i64,
        handler: Handler,
        handler_time: Option<Duration>,
        stats: Option<&HttpStats>,
    ) -> Result<i64, String> {
        let server_site = self.effect_site.get();
        let live = matches!(*self.trace.borrow(), Trace::Live);
        let mut wire = String::new();
        let mut buffers = RequestBuffers::default();
        // Only the prefix returned by read is appended to this request.
        // Initialize the scratch space once, including for fragmented reads.
        let mut bytes = [0; 4096];
        let mut served = 0;
        let mut connection = None;
        let mut carry = Vec::new();
        // Keep Winsock in blocking mode. A miss there adds two ioctlsocket
        // calls and another recv before the next connection can be accepted.
        // Persistent connections and TLS always use timed blocking I/O.
        let plain_once = !EXTENDED && matches!(self.transport, Transport::Off);
        let mut socket = socket.map(|s| RequestListener::new(s, plain_once));
        let probe_ready = cfg!(unix) && plain_once;
        let mut blocking_left = 0;
        let mut probe_interval = 4;
        while limit == 0 || served < limit {
            let mut parsed = None;
            let mut reused = false;
            self.effect_site.set(server_site);
            let frame = self.exchange("server.request", &[], || loop {
                if let Some(pool) = &mut pool {
                    let (session, frame) = pool.next(&self.transport, &mut buffers, &mut bytes)?;
                    reused = session.reused;
                    connection = Some(session.stream);
                    carry = session.carry;
                    let (data, request) = frame.map_err(|code| code.to_string())?;
                    parsed = Some(request);
                    return Ok(data);
                }
                let idle = EXTENDED && connection.is_some();
                if !idle {
                    let stream = socket
                        .as_mut()
                        .unwrap()
                        .accept(probe_ready && blocking_left == 0)
                        .map_err(|e| format!("accept: {e}"))?;
                    connection = Some(self.transport.wrap(stream)?);
                }
                let stream = connection.as_mut().unwrap();
                if idle {
                    stream.restart()
                }
                let result = receive_frame::<EXTENDED, false>(
                    stream,
                    std::mem::take(&mut wire),
                    &mut carry,
                    &mut buffers,
                    &mut bytes,
                    idle,
                    live,
                );
                // Space out misses on sparse traffic. Count connections,
                // never sleep or delay a request. A ready socket restores
                // immediate reads, even after a long sequence of misses.
                if probe_ready {
                    if blocking_left > 0 {
                        blocking_left -= 1;
                    } else if matches!(stream, Connection::Plain(io) if !io.immediate) {
                        blocking_left = probe_interval - 1;
                        probe_interval = (2 * probe_interval).min(64);
                    } else {
                        probe_interval = 4;
                    }
                }
                match result {
                    Ok(Some((data, req))) => {
                        reused = idle;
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
            let sample = stats.map(|stats| {
                HttpSample::begin(
                    stats,
                    reused,
                    rejected,
                    !rejected && matches!(handler, Handler::Parallel(_)),
                )
            });
            let mut keep = false;
            let mut producer = None;
            let mut completed = None;
            let (response, head) = match frame {
                Ok(data) => {
                    let request = match parsed {
                        Some(req) => req,
                        None => parse_frame(&data, EXTENDED, &mut buffers)?,
                    };
                    let head = request.field_method == "HEAD";
                    keep = EXTENDED
                        && (limit == 0 || served + 1 < limit)
                        && data
                            .lines()
                            .next()
                            .is_some_and(|s| s.ends_with(" HTTP/1.1"))
                        && !request.field_headers.get("connection").is_some_and(|s| {
                            s.split(',').any(|x| x.trim().eq_ignore_ascii_case("close"))
                        });
                    wire = data;
                    if let Some(time) = handler_time {
                        self.reply_buffers.deadline.set(Some(Instant::now() + time));
                    }
                    match handler {
                        // Workers execute only a statically pure callback.
                        // Recording and replay must serialize each reply
                        // together with its request and delivery outcome.
                        Handler::Parallel(route) if live => {
                            let mut session = HttpSession {
                                stream: connection.take().unwrap(),
                                carry: std::mem::take(&mut carry),
                                reused: true,
                            };
                            session.recycle(&mut wire);
                            pool.as_mut()
                                .unwrap()
                                .submit(HttpJob::Route(session, route, request, keep, sample))?;
                            served += 1;
                            continue;
                        }
                        Handler::Once(route)
                        | Handler::Persistent(route)
                        | Handler::Parallel(route) => {
                            let reply = route(self, &request);
                            keep &= !self.reply_buffers.stopping.get();
                            completed = Some(request);
                            (Some(reply), head)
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
            let reusable = if let Some(ref reply) = response {
                if wire_reply(&mut wire, reply, head, keep).is_none() {
                    keep = false;
                    wire_reply(
                        &mut wire,
                        &self.http_text(500, reason(500).into()),
                        head,
                        false,
                    )
                    .unwrap();
                    None
                } else {
                    response
                }
            } else {
                wire.clear();
                write!(wire,"HTTP/1.1 200 OK\r\nConnection: {}\r\nContent-Type: text/plain; charset=utf-8\r\nTransfer-Encoding: chunked\r\n\r\n",if keep{"keep-alive"}else{"close"}).unwrap();
                None
            };
            // A final send already starts its own write deadline.
            if keep || producer.is_some() {
                if let Some(stream) = connection.as_mut() {
                    stream.restart()
                }
            }
            let mut index = 0;
            let mut total = 0;
            loop {
                // Store the exact bytes and delivery outcome for each write.
                let last = producer.is_none();
                self.effect_site.set(server_site);
                // Live final writes can complete on a worker. Recordings
                // and generators observe delivery before the next effect.
                if last && live {
                    if let Some(pool) = &mut pool {
                        let session = HttpSession {
                            stream: connection.take().unwrap(),
                            carry: std::mem::take(&mut carry),
                            reused: true,
                        };
                        pool.finish(session, &mut wire, keep, rejected)?;
                        break;
                    }
                }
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
                keep &= !self.reply_buffers.stopping.get();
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
            // Start delivery before draining the request map and clearing
            // reply storage. Neither pool is needed until the next request.
            if let Some(request) = completed {
                buffers.recycle(request);
            }
            if let Some(reply) = reusable {
                self.reply_buffers.recycle(reply);
            }
            if EXTENDED && !keep {
                connection = None;
                carry.clear()
            }
            if let (Some(pool), true) = (&mut pool, keep) {
                if let Some(stream) = connection.take() {
                    pool.park(HttpSession {
                        stream,
                        carry: std::mem::take(&mut carry),
                        reused: true,
                    })?;
                }
            }
            if wire.capacity() > HEADER_LIMIT {
                wire = String::new()
            }
            if handler_time.is_some() {
                self.reply_buffers.deadline.set(None);
            }
            served += 1;
            if self.reply_buffers.stopping.get() {
                break;
            }
        }
        Ok(served)
    }
}

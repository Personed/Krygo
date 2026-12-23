// Embedded verbatim into each generated application. Keep this file std-only.
#![forbid(unsafe_code)]
#![allow(
    dead_code,
    unused_variables,
    unused_mut,
    non_snake_case,
    non_camel_case_types,
    unused_parens
)]

use std::cell::{Cell, RefCell};
use std::fmt::{Debug, Display, Write as _};
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Lines, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[cold]
#[inline(never)]
fn fail(message: impl Display) -> ! {
    eprintln!("krygo: {message}");
    std::process::exit(1)
}

fn io_or_fail<T>(v: io::Result<T>) -> T {
    v.unwrap_or_else(|e| fail(e))
}

#[cold]
#[inline(never)]
fn arithmetic_error(line: usize, column: usize) -> ! {
    fail(format_args!(
        "{line}:{column} integer overflow or division by zero"
    ))
}

#[inline]
fn integer(v: Option<i64>, line: usize, column: usize) -> i64 {
    v.unwrap_or_else(|| arithmetic_error(line, column))
}

#[inline(always)]
fn small_rem(value: i64, modulus: i64) -> i64 {
    match u32::try_from(value) {
        Ok(n) => (n % modulus as u32) as i64,
        Err(_) => value % modulus,
    }
}

// The first failed trial rules out all of its multiples. Every 'first'
// steps we reach one. Still test the square at those positions: the
// caller can observe the first out-of-range value and its overflow site.
#[inline(always)]
fn divisor_scan(n: i64, first: i64, step: i64, line: usize, col: usize) -> i64 {
    let mut d = first;
    if d * d > n || n % d == 0 {
        return d;
    }
    loop {
        for _ in 1..first {
            d += step;
            if integer(d.checked_mul(d), line, col) > n || n % d == 0 {
                return d;
            }
        }
        d += step;
        if integer(d.checked_mul(d), line, col) > n {
            return d;
        }
    }
}

fn check(ok: bool, line: usize, column: usize) {
    if !ok {
        fail(format_args!("{line}:{column} assertion failed"))
    }
}

fn check_eq<T: PartialEq + Debug>(a: T, b: T, line: usize, column: usize) {
    if a != b {
        fail(format_args!(
            "{line}:{column} assertion failed, {a:?} != {b:?}"
        ))
    }
}

#[inline(never)]
fn grant_root(path: &Path) -> PathBuf {
    let root = path
        .canonicalize()
        .unwrap_or_else(|e| fail(format_args!("invalid directory {path:?}: {e}")));
    if !root.is_dir() {
        fail(format_args!("expected a directory: {path:?}"))
    }
    root
}

// Require an exact origin, including the scheme and any explicit port.
// Only DNS names and IPv4 are accepted. Keep the transport's URL grammar
// small so that its authority cannot be reinterpreted as user information.
#[inline(never)]
fn http_origin(url: &str) -> Option<&str> {
    if url.len() > 8192 {
        return None;
    }
    let (scheme, authority) = url.split_once("://")?;
    if !matches!(scheme, "http" | "https") {
        return None;
    }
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
    Some(url)
}

const MAX_BYTES: usize = 1_048_576;
const HEADER: &str = "krygo-trace 1";
enum Trace {
    Live,
    Record(File),
    Replay(Lines<BufReader<File>>),
    // Individual workers never borrow the parent's trace. Length-prefixed
    // frames nest without re-encoding the payload at every level.
    Capture(String),
    Playback { data: String, offset: usize },
}

struct Runtime {
    trace: RefCell<Trace>,
    index: Cell<usize>,
    effect_site: Cell<Option<(usize, usize)>>,
    step: Cell<bool>,
    until: usize,
    deadline: WorkerDeadline,
    env_keys: Vec<String>,
    read_root: Option<PathBuf>,
    write_root: Option<PathBuf>,
    // Empty verb grants GET and POST. The authority must still match exactly.
    origins: Vec<(String, &'static str)>,
    listeners: Vec<std::net::SocketAddr>,
    input_buffer: InputBuffer,
    reply_buffers: ReplyBuffers,
    transport: Transport,
    recording: Option<PathBuf>,
}

fn encode(s: &str) -> String {
    hex_encode(s.as_bytes())
}

fn hex_encode(s: &[u8]) -> String {
    let mut result = String::with_capacity(s.len() * 2);
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for &byte in s {
        result.push(HEX[(byte >> 4) as usize] as char);
        result.push(HEX[(byte & 15) as usize] as char);
    }
    result
}

fn decode(s: &str) -> Option<String> {
    String::from_utf8(hex_decode(s)?).ok()
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    fn nibble(b: u8) -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    }
    if s.len() % 2 != 0 {
        return None;
    }
    let mut bytes = Vec::with_capacity(s.len() / 2);
    for pair in s.as_bytes().chunks_exact(2) {
        bytes.push(nibble(pair[0])? << 4 | nibble(pair[1])?);
    }
    Some(bytes)
}

impl Runtime {
    // Diagnostics belong to this runtime, including in nested task workers.
    #[inline]
    fn site<T>(&self, value: T, line: usize, col: usize) -> T {
        self.effect_site.set(Some((line, col)));
        value
    }

    // Keep malformed-trace diagnostics stable. A source location is only
    // meaningful when the program requests a different effect or value.
    #[cold]
    #[inline(never)]
    fn replay_mismatch(&self, message: std::fmt::Arguments<'_>) -> ! {
        eprintln!("krygo: {message}");
        if let Some((line, col)) = self.effect_site.get() {
            eprintln!("at line {line}:{col}")
        }
        std::process::exit(1)
    }

    // An argument-free process and a pure worker both start without grants.
    fn live() -> Self {
        Self {
            trace: RefCell::new(Trace::Live),
            index: Cell::new(0),
            effect_site: Cell::new(None),
            step: Cell::new(false),
            until: 0,
            deadline: Default::default(),
            env_keys: vec![],
            read_root: None,
            write_root: None,
            origins: vec![],
            listeners: vec![],
            input_buffer: Default::default(),
            reply_buffers: Default::default(),
            transport: Transport::Off,
            recording: None,
        }
    }

    fn start() -> Self {
        let mut args = std::env::args_os();
        args.next();
        if args.len() == 0 && !cfg!(feature = "krygo_tls") {
            return Self::live();
        }
        Self::configured(args)
    }

    #[cold]
    #[inline(never)]
    fn configured(mut args: std::env::ArgsOs) -> Self {
        let count = args.len();
        let mut step = false;
        let mut until = 0;
        let mut env_keys = vec![];
        let mut read_root = None;
        let mut write_root = None;
        let mut origins = vec![];
        let mut listeners = vec![];
        let mut recording = None;
        let mut cert = None;
        let mut key = None;
        let mut log = None;
        while let Some(option) = args.next() {
            let flag = option.to_str().unwrap_or("");
            if flag == "--step" && !step {
                step = true;
                continue;
            }
            let value = args.next().unwrap_or_else(|| fail("expected option value"));
            let path = Path::new(&value);
            match flag {
                "--until" if until == 0 => {
                    let number = value.to_str().unwrap_or("");
                    until = number.parse().unwrap_or(0);
                    if until == 0 || number.starts_with('+') {
                        fail("expected a positive event number for --until")
                    }
                }
                "--record" | "--replay" if log.is_none() => {
                    log = Some((flag == "--replay", PathBuf::from(value)))
                }
                "--allow-env" => {
                    let name = value.to_str().unwrap_or("");
                    if name.is_empty()
                        || name.as_bytes()[0].is_ascii_digit()
                        || !name.bytes().all(|b| b == b'_' || b.is_ascii_alphanumeric())
                    {
                        fail("expected --allow-env KEY with a portable variable name")
                    }
                    if ENV_GRANTS {
                        env_keys.push(name.to_owned());
                    }
                }
                "--allow-read" if read_root.is_none() => read_root = Some(grant_root(path)),
                "--allow-write" if write_root.is_none() => write_root = Some(grant_root(path)),
                "--tls-cert" if cert.is_none() => cert = Some(PathBuf::from(value)),
                "--tls-key" if key.is_none() => key = Some(PathBuf::from(value)),
                "--allow-listen" => {
                    let addr = value
                        .to_str()
                        .and_then(|s| s.parse().ok())
                        .unwrap_or_else(|| fail("expected --allow-listen IP:PORT"));
                    if NETWORK_GRANTS {
                        listeners.push(addr);
                    }
                }
                "--allow-net" | "--allow-net-get" | "--allow-net-post" => {
                    let s = value.to_str().unwrap_or("");
                    if http_origin(s).is_none() {
                        fail(format_args!("expected {flag} http[s]://host[:port]"))
                    }
                    if NETWORK_GRANTS {
                        let verb = match flag {
                            "--allow-net-get" => "GET",
                            "--allow-net-post" => "POST",
                            _ => "",
                        };
                        origins.push((s.to_owned(), verb));
                    }
                }
                _ => fail(format_args!("unknown or duplicate option {flag}")),
            }
        }
        if (step || until > 0) && !matches!(log, Some((true, _))) {
            fail("--step and --until require --replay")
        }
        let transport = Transport::configure(cert, key, matches!(log, Some((true, _))));
        let trace = match log {
            None => Trace::Live,
            Some((false, path)) => {
                let mut options = OpenOptions::new();
                options.create_new(true).write(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                let mut file = options
                    .open(&path)
                    .unwrap_or_else(|e| fail(format_args!("cannot create trace {path:?}: {e}")));
                io_or_fail(writeln!(file, "{HEADER}"));
                recording = Some(io_or_fail(path.canonicalize()));
                Trace::Record(file)
            }
            Some((true, path)) if count == 2 + usize::from(step) + 2 * usize::from(until > 0) => {
                let file = File::open(&path)
                    .unwrap_or_else(|e| fail(format_args!("cannot open trace {path:?}: {e}")));
                let mut lines = BufReader::new(file).lines();
                if io_or_fail(lines.next().transpose()).as_deref() != Some(HEADER) {
                    fail("invalid or unsupported trace header");
                }
                Trace::Replay(lines)
            }
            _ => fail("replay takes a trace and no grants"),
        };
        Self {
            trace: RefCell::new(trace),
            index: Cell::new(0),
            effect_site: Cell::new(None),
            step: Cell::new(step),
            until,
            deadline: Default::default(),
            env_keys,
            read_root,
            write_root,
            origins,
            listeners,
            input_buffer: Default::default(),
            reply_buffers: Default::default(),
            transport,
            recording,
        }
    }

    #[cold]
    fn stop_replay(count: usize) -> ! {
        io_or_fail(io::stdout().flush());
        let unit = if count == 1 { "event" } else { "events" };
        eprintln!("replay stopped after {count} {unit} (partial replay)");
        std::process::exit(0)
    }

    // Call after the operation has checked its arguments and any output.
    #[inline]
    fn completed(&self) {
        if self.until != 0 && self.index.get() == self.until {
            Self::stop_replay(self.until)
        }
    }

    #[cold]
    fn prompt(&self, id: usize, kind: &str) {
        eprint!("event {id} {kind}");
        if let Some((line, col)) = self.effect_site.get() {
            eprint!(" at line {line}:{col}");
        }
        loop {
            eprintln!(" [Enter] step  [c] continue  [q] quit");
            let mut command = String::new();
            if io_or_fail(io::stdin().read_line(&mut command)) == 0 {
                fail("unexpected end of replay commands")
            }
            match command.trim_end_matches(['\r', '\n']) {
                "" => return,
                "c" => return self.step.set(false),
                "q" => Self::stop_replay(id - 1),
                _ => eprint!("unknown replay command"),
            }
        }
    }

    // The read closure is never invoked during replay.
    fn event(&self, kind: &str, read: impl FnOnce() -> String) -> String {
        let id = self.index.get() + 1;
        self.index.set(id);
        let trace = &mut *self.trace.borrow_mut();
        match trace {
            Trace::Live => read(),
            Trace::Record(_) | Trace::Capture(_) => {
                let value = read();
                Self::record_value(trace, kind, &value);
                value
            }
            _ => self.replay_value(trace, id, kind),
        }
    }

    // Share the encoder across all closure types. A program without a
    // task import can neither produce nor consume nested worker frames.
    #[cold]
    #[inline(never)]
    fn record_value(trace: &mut Trace, kind: &str, value: &str) {
        match trace {
            Trace::Record(file) => io_or_fail(writeln!(file, "{kind}\t{}", encode(value))),
            Trace::Capture(log) if TASK_TRACES => {
                write!(log, "{kind}\t{}:{value}", value.len()).unwrap()
            }
            _ => unreachable!(),
        }
    }

    // All event producers share one replay parser, independent of the
    // closure used for a live read.
    #[cold]
    #[inline(never)]
    fn replay_value(&self, trace: &mut Trace, id: usize, kind: &str) -> String {
        match trace {
            Trace::Playback { data, offset } if TASK_TRACES => {
                let (tag, frame) = data[*offset..]
                    .split_once('\t')
                    .unwrap_or_else(|| fail(format_args!("missing worker event {id} ({kind})")));
                if tag != kind {
                    self.replay_mismatch(format_args!(
                        "worker replay mismatch at event {id}: expected {kind}"
                    ))
                }
                let (len, rest) = frame
                    .split_once(':')
                    .unwrap_or_else(|| fail("invalid worker trace"));
                let value = len
                    .parse::<usize>()
                    .ok()
                    .and_then(|n| rest.get(..n))
                    .unwrap_or_else(|| fail("invalid worker trace length"));
                *offset = data.len() - rest.len() + value.len();
                value.to_owned()
            }
            Trace::Replay(lines) => {
                #[cfg(krygo_debug)]
                if kind != "end" {
                    dbg_stop(id, kind, self.effect_site.get());
                }
                if self.step.get() && kind != "end" {
                    self.prompt(id, kind);
                }
                let line = io_or_fail(lines.next().transpose()).unwrap_or_else(|| {
                    fail(format_args!("trace ended before event {id} ({kind})"))
                });
                let (tag, data) = line
                    .split_once('\t')
                    .unwrap_or_else(|| fail(format_args!("malformed trace event {id}")));
                if tag != kind {
                    self.replay_mismatch(format_args!(
                        "replay mismatch at event {id}: program requested {kind}"
                    ));
                }
                decode(data)
                    .unwrap_or_else(|| fail(format_args!("invalid text at trace event {id}")))
            }
            _ => unreachable!(),
        }
    }

    // Each operation has a fixed arity. Length prefixes distinguish empty
    // values and embedded separators. The result also captures failures.
    fn exchange(
        &self,
        kind: &str,
        args: &[&str],
        live: impl FnOnce() -> Result<String, String>,
    ) -> Result<String, String> {
        if matches!(*self.trace.borrow(), Trace::Live) {
            return live();
        }
        let mut request = String::new();
        for arg in args {
            write!(request, "{}:{arg}", arg.len()).unwrap()
        }
        let entry = self.event(kind, || match live() {
            Ok(s) => format!("{request}+{s}"),
            Err(e) => format!("{request}-{e}"),
        });
        let value = entry.strip_prefix(&request).unwrap_or_else(|| {
            self.replay_mismatch(format_args!(
                "replay mismatch at event {}: {kind} arguments changed",
                self.index.get()
            ))
        });
        let result = if let Some(s) = value.strip_prefix('+') {
            if !trace_success(kind, s) {
                self.replay_mismatch(format_args!(
                    "invalid {kind} trace result at event {}",
                    self.index.get()
                ))
            }
            Ok(s.to_owned())
        } else if let Some(e) = value.strip_prefix('-') {
            Err(e.to_owned())
        } else {
            fail(format_args!("invalid {kind} trace result"))
        };
        self.completed();
        result
    }

    fn output(&self, s: String) {
        if !matches!(*self.trace.borrow(), Trace::Live) && self.event("out", || s.clone()) != s {
            self.replay_mismatch(format_args!(
                "output mismatch at event {}",
                self.index.get()
            ));
        }
        io_or_fail(writeln!(io::stdout().lock(), "{s}"));
        self.completed();
    }

    fn now_ms(&self) -> i64 {
        let timestamp = self.event("clock", || {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_else(|_| fail("system clock precedes the Unix epoch"))
                .as_millis()
                .to_string()
        });
        let ms = timestamp
            .parse::<i64>()
            .ok()
            .filter(|_| timestamp.bytes().all(|b| b.is_ascii_digit()))
            .unwrap_or_else(|| fail("invalid timestamp in trace"));
        self.completed();
        ms
    }
    fn finish(&self) {
        self.effect_site.set(None);
        if !self.event("end", String::new).is_empty() {
            fail("invalid trace terminator");
        }
        match &mut *self.trace.borrow_mut() {
            Trace::Replay(lines) => {
                if io_or_fail(lines.next().transpose()).is_some() {
                    fail("unexpected data after trace terminator");
                }
                if self.until > 0 {
                    fail("--until is past the last recorded event")
                }
                eprintln!("replay verified ({} events)", self.index.get() - 1);
            }
            Trace::Record(file) => io_or_fail(file.flush()),
            Trace::Live => {}
            Trace::Capture(_) | Trace::Playback { .. } => unreachable!(),
        }
    }
}

// Keep the extent of each speculative allocation bounded even when a range
// crosses the entire integer domain or its first item raises a diagnostic.
#[inline]
fn append_range(mut first: i64, end: i64, items: &mut Vec<i64>, mut value: impl FnMut(i64) -> i64) {
    while first < end {
        let stop = first.saturating_add(8192).min(end);
        items.extend((first..stop).map(&mut value));
        first = stop;
    }
}

// When the sole entry is replaced, none of its (potentially nested)
// data belongs in the result. Preserve the normal tree clone for other
// updates so a large map never needs to be rebuilt entry by entry.
fn map_snapshot<K: Ord + Clone, V: Clone>(
    source: &std::collections::BTreeMap<K, V>,
    key: K,
    item: V,
) -> std::collections::BTreeMap<K, V> {
    let mut result = if source.len() == 1 && source.contains_key(&key) {
        std::collections::BTreeMap::new()
    } else {
        source.clone()
    };
    result.insert(key, item);
    result
}

fn sequence_ref<T>(items: &[T], index: i64) -> Option<&T> {
    items.get(usize::try_from(index).ok()?)
}

fn sequence_get<T: Clone>(items: &[T], index: i64) -> Option<T> {
    sequence_ref(items, index).cloned()
}

fn sequence_set<T, C: AsMut<[T]>>(mut items: C, index: i64, value: T) -> Option<C> {
    *items.as_mut().get_mut(usize::try_from(index).ok()?)? = value;
    Some(items)
}

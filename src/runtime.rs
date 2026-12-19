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
use std::io::{self, BufRead, BufReader, Lines, Write as _};
use std::time::{SystemTime, UNIX_EPOCH};

fn fail(message: impl Display) -> ! {
    eprintln!("krygo: {message}");
    std::process::exit(1)
}

fn io_or_fail<T>(v: io::Result<T>) -> T {
    v.unwrap_or_else(|e| fail(e))
}

fn integer(v: Option<i64>, line: usize, column: usize) -> i64 {
    v.unwrap_or_else(|| {
        fail(format!(
            "{line}:{column} integer overflow or division by zero"
        ))
    })
}

fn check(ok: bool, line: usize, column: usize) {
    if !ok {
        fail(format!("{line}:{column} assertion failed"))
    }
}

fn check_eq<T: PartialEq + Debug>(a: T, b: T, line: usize, column: usize) {
    if a != b {
        fail(format!("{line}:{column} assertion failed, {a:?} != {b:?}"))
    }
}

const HEADER: &str = "krygo-trace 1";
enum Trace {
    Live,
    Record(File),
    Replay(Lines<BufReader<File>>),
}

struct Runtime {
    trace: RefCell<Trace>,
    index: Cell<usize>,
}

fn encode(s: &str) -> String {
    let mut result = String::with_capacity(s.len() * 2);
    for byte in s.bytes() {
        write!(result, "{byte:02x}").unwrap();
    }
    result
}

fn decode(s: &str) -> Option<String> {
    if s.len() % 2 != 0 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let bytes = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    String::from_utf8(bytes).ok()
}

impl Runtime {
    fn start() -> Self {
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        let trace = match args.as_slice() {
            [] => Trace::Live,
            [flag, path] if flag == "--record" => {
                let mut options = OpenOptions::new();
                options.create_new(true).write(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                let mut file = options
                    .open(path)
                    .unwrap_or_else(|e| fail(format!("cannot create trace {path:?}: {e}")));
                io_or_fail(writeln!(file, "{HEADER}"));
                Trace::Record(file)
            }
            [flag, path] if flag == "--replay" => {
                let file = File::open(path)
                    .unwrap_or_else(|e| fail(format!("cannot open trace {path:?}: {e}")));
                let mut lines = BufReader::new(file).lines();
                if io_or_fail(lines.next().transpose()).as_deref() != Some(HEADER) {
                    fail("invalid or unsupported trace header");
                }
                Trace::Replay(lines)
            }
            _ => fail("expected no arguments, --record FILE or --replay FILE"),
        };
        Self {
            trace: RefCell::new(trace),
            index: Cell::new(0),
        }
    }

    // The read closure is never invoked during replay.
    fn event(&self, kind: &str, read: impl FnOnce() -> String) -> String {
        let id = self.index.get() + 1;
        self.index.set(id);
        match &mut *self.trace.borrow_mut() {
            Trace::Live => read(),
            Trace::Record(file) => {
                let value = read();
                io_or_fail(writeln!(file, "{kind}\t{}", encode(&value)));
                value
            }
            Trace::Replay(lines) => {
                let line = io_or_fail(lines.next().transpose())
                    .unwrap_or_else(|| fail(format!("trace ended before event {id} ({kind})")));
                let (tag, data) = line
                    .split_once('\t')
                    .unwrap_or_else(|| fail(format!("malformed trace event {id}")));
                if tag != kind {
                    fail(format!(
                        "replay mismatch at event {id}: program requested {kind}"
                    ));
                }
                decode(data).unwrap_or_else(|| fail(format!("invalid text at trace event {id}")))
            }
        }
    }

    fn output(&self, s: String) {
        let expected = self.event("out", || s.clone());
        if expected != s {
            fail(format!("output mismatch at event {}", self.index.get()));
        }
        io_or_fail(writeln!(io::stdout().lock(), "{s}"));
    }

    fn input(&self) -> String {
        self.event("in", || {
            let mut s = String::new();
            if io_or_fail(io::stdin().read_line(&mut s)) == 0 {
                fail("unexpected end of input");
            }
            if s.ends_with('\n') {
                s.pop();
                if s.ends_with('\r') {
                    s.pop();
                }
            }
            s
        })
    }

    fn now_ms(&self) -> i64 {
        self.event("clock", || {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_else(|_| fail("system clock precedes the Unix epoch"))
                .as_millis()
                .to_string()
        })
        .parse()
        .unwrap_or_else(|_| fail("invalid timestamp in trace"))
    }
    fn finish(&self) {
        if !self.event("end", String::new).is_empty() {
            fail("invalid trace terminator");
        }
        match &mut *self.trace.borrow_mut() {
            Trace::Replay(lines) => {
                if io_or_fail(lines.next().transpose()).is_some() {
                    fail("unexpected data after trace terminator");
                }
                eprintln!("replay verified ({} events)", self.index.get() - 1);
            }
            Trace::Record(file) => io_or_fail(file.flush()),
            Trace::Live => {}
        }
    }
}

fn sequence_get<T: Clone>(items: &[T], index: i64) -> Option<T> {
    items.get(usize::try_from(index).ok()?).cloned()
}

fn sequence_set<T, C: AsMut<[T]>>(mut items: C, index: i64, value: T) -> Option<C> {
    *items.as_mut().get_mut(usize::try_from(index).ok()?)? = value;
    Some(items)
}

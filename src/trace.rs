//! Read v1 recordings without loading a compiler, running code or accessing grants.
use super::{bad_args, Result};
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Write},
    rc::Rc,
};
include!("runtime/trace_results.rs");

struct Events {
    input: BufReader<File>,
    line: String,
    bytes: Vec<u8>,
    count: usize,
    ended: bool,
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Counts {
    events: usize,
    bytes: u64,
    errors: usize,
    nested: usize,
}
impl Counts {
    fn add(&mut self, item: &Self) {
        self.events += item.events;
        self.bytes += item.bytes;
        self.errors += item.errors;
        self.nested += item.nested;
    }
}
#[derive(PartialEq)]
struct Event<'a> {
    kind: &'a str,
    value: &'a str,
    counts: Counts,
}

fn frame(text: &str) -> Option<(&str, &str)> {
    let (size, rest) = text.split_once(':')?;
    if !size.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = size.parse::<usize>().ok()?;
    Some((rest.get(..n)?, rest.get(n..)?))
}
// Only tags accepted here may reach the redacted report. No request frames,
// payloads or free-form diagnostic strings are included in its data model.
fn valid(tag: &str, mut data: &str, depth: u8, counts: &mut Counts) -> bool {
    if depth > 64 {
        return false;
    }
    let args = match tag {
        "end" => return depth == 0 && data.is_empty(),
        "in" | "out" => return true,
        "server.cancelled" => return matches!(data, "0" | "1"),
        "task.deadline" | "task.cancelled" => return matches!(data, "true" | "false"),
        "clock" => {
            return data.parse::<i64>().is_ok_and(|n| n >= 0)
                && data.bytes().all(|b| b.is_ascii_digit())
        }
        "task.batch" => {
            let mut fields = data.split(':');
            let op = fields.next();
            let count = fields.next().and_then(|n| n.parse::<usize>().ok());
            let limit = fields.next().and_then(|n| n.parse::<i64>().ok());
            let known = match op {
                Some("batch" | "try_map" | "batch_until") => true,
                Some("batch_timeout") => fields
                    .next()
                    .is_some_and(|n| n.parse::<i64>().is_ok_and(|ms| ms >= 0)),
                _ => false,
            };
            return known && count.is_some() && limit.is_some() && fields.next().is_none();
        }
        "task.item" => {
            while !data.is_empty() {
                let Some((kind, rest)) = data.split_once('\t') else {
                    return false;
                };
                let Some((value, next)) = frame(rest) else {
                    return false;
                };
                counts.nested += 1;
                if !valid(kind, value, depth + 1, counts) {
                    return false;
                }
                data = next;
            }
            return true;
        }
        "fs.read" | "fs.exists" | "server.reply" | "env.get" | "bytes.read" | "time.sleep" => 1,
        "fs.write" | "fs.create" | "bytes.write" | "http.get" | "http.post" | "server.bind" => 2,
        "server.request" => 0,
        _ => return false,
    };
    for i in 0..args {
        let Some((arg, next)) = frame(data) else {
            return false;
        };
        if tag == "bytes.write" && i == 1 && !trace_bytes(arg)
            || tag == "time.sleep" && !arg.parse::<i64>().is_ok_and(|ms| ms >= 0)
        {
            return false;
        }
        data = next;
    }
    if data.starts_with('-') {
        counts.errors += 1;
        return true;
    }
    data.strip_prefix('+')
        .is_some_and(|s| trace_success(tag, s))
}
fn strip_eol(line: &str) -> &str {
    match line.strip_suffix('\n') {
        Some(s) => s.strip_suffix('\r').unwrap_or(s),
        None => line,
    }
}

fn digit(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

impl Events {
    fn open(path: &OsString) -> Result<Self> {
        let mut input =
            BufReader::with_capacity(65536, File::open(path).map_err(|e| e.to_string())?);
        let mut line = String::new();
        input.read_line(&mut line).map_err(|e| e.to_string())?;
        if strip_eol(&line) != "krygo-trace 1" {
            return Err("invalid or unsupported trace header".into());
        }
        Ok(Self {
            input,
            line,
            bytes: Vec::new(),
            count: 0,
            ended: false,
        })
    }

    // Exactly equal, newline-terminated frames obey the same validation rules
    // at every event index. Coalesce runs already present in the read buffer.
    // An incomplete line or a nonmatching byte goes through the full decoder.
    fn verify(&mut self) -> Result<()> {
        while self.read()?.is_some() {
            let frame = self.line.as_bytes();
            if !frame.ends_with(b"\n") {
                continue;
            }
            let buf = self.input.buffer();
            let mut n = 0;
            while buf[n..].starts_with(frame) {
                n += frame.len();
            }
            self.count += n / frame.len();
            self.input.consume(n);
        }
        Ok(())
    }

    // A verification pass can visit millions of short events. Borrow each
    // tag and decoded value from scratch buffers until the next read.
    fn read(&mut self) -> Result<Option<Event<'_>>> {
        if self.ended {
            return Ok(None);
        }
        let bad = || format!("malformed trace event {}", self.count + 1);
        self.line.clear();
        if self.input.read_line(&mut self.line).map_err(|_| bad())? == 0 {
            return Err("trace missing end marker".into());
        }
        let (kind, hex) = strip_eol(&self.line).split_once('\t').ok_or_else(bad)?;
        if hex.len() % 2 != 0 {
            return Err(bad());
        }
        self.bytes.clear();
        self.bytes.reserve(hex.len() / 2);
        for pair in hex.as_bytes().chunks_exact(2) {
            let high = digit(pair[0]).ok_or_else(bad)?;
            let low = digit(pair[1]).ok_or_else(bad)?;
            self.bytes.push(high << 4 | low);
        }
        let value = std::str::from_utf8(&self.bytes).map_err(|_| bad())?;
        let mut counts = Counts {
            events: 1,
            bytes: value.len() as u64,
            ..Counts::default()
        };
        if !valid(kind, value, 0, &mut counts) {
            return Err(bad());
        }
        if kind == "end" {
            if !self.input.fill_buf().map_err(|_| bad())?.is_empty() {
                return Err("unexpected data after trace terminator".into());
            }
            self.ended = true;
            return Ok(None);
        }
        self.count += 1;
        Ok(Some(Event {
            kind,
            value,
            counts,
        }))
    }
}

pub(super) fn run(args: &[OsString]) -> Result<u8> {
    let [op, path, rest @ ..] = args else {
        return Err(bad_args());
    };
    let (inspect, reveal, mut second) = match (op.to_str(), rest) {
        (Some("checkpoint"), [at, event, out, file]) if at == "--at" && out == "-o" => {
            return checkpoint(path, positive(event, "--at")?, file)
        }
        (Some("inspect"), []) => (true, false, None),
        (Some("inspect"), [flag]) if flag == "--show-values" => (true, true, None),
        (Some("export"), [log, options @ ..]) if path == "--redacted" => {
            return report("export", log, options, true)
        }
        (Some(op @ ("stats" | "timeline" | "export")), _) => return report(op, path, rest, false),
        (Some("verify"), []) => (false, false, None),
        (Some("diff"), [other]) => (false, false, Some(Events::open(other)?)),
        _ => return Err(bad_args()),
    };
    let mut a = Events::open(path)?;
    if !inspect && second.is_none() {
        a.verify()?;
        println!("valid trace ({} events)", a.count);
        return Ok(0);
    }
    loop {
        let id = a.count + 1;
        let next = a.read()?;
        if let Some(b) = second.as_mut() {
            let other = b.read()?;
            if next != other {
                return Err(format!(
                    "first difference at event {id} ({} vs {})",
                    next.map_or("end", |v| v.kind),
                    other.map_or("end", |v| v.kind)
                ));
            }
        }
        let Some(Event { kind, value, .. }) = next else {
            break;
        };
        if inspect {
            let display = if reveal {
                format!("{value:?}")
            } else {
                format!("[redacted, {} bytes]", value.len())
            };
            println!("{id}\t{kind}\t{display}")
        }
    }
    println!(
        "{} ({} events)",
        if second.is_some() {
            "traces match"
        } else {
            "valid trace"
        },
        a.count
    );
    Ok(0)
}

pub(super) fn positive(value: &OsStr, flag: &str) -> Result<usize> {
    value
        .to_str()
        .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("expected a positive event number for {flag}"))
}

#[derive(Default)]
struct Report {
    total: Counts,
    kinds: BTreeMap<Rc<str>, Counts>,
    timeline: Vec<(usize, Rc<str>, Counts)>,
}

impl Report {
    fn write(&self, output: impl Write, json: bool, timeline: bool) -> io::Result<()> {
        let mut out = BufWriter::new(output);
        let n = &self.total;
        if json {
            write!(
                out,
                r#"{{"format":"krygo-redacted","version":1,"redacted":true,"events":{},"bytes":{},"errors":{},"nested":{},"kinds":["#,
                n.events, n.bytes, n.errors, n.nested
            )?;
            for (i, (kind, row)) in self.kinds.iter().enumerate() {
                if i > 0 {
                    write!(out, ",")?;
                }
                write!(
                    out,
                    r#"{{"kind":"{kind}","events":{},"bytes":{},"errors":{},"nested":{}}}"#,
                    row.events, row.bytes, row.errors, row.nested
                )?;
            }
            write!(out, "]")?;
            if timeline {
                write!(out, r#","timeline":["#)?;
                for (i, (id, kind, row)) in self.timeline.iter().enumerate() {
                    if i > 0 {
                        write!(out, ",")?;
                    }
                    write!(
                        out,
                        r#"{{"event":{id},"kind":"{kind}","bytes":{},"errors":{},"nested":{}}}"#,
                        row.bytes, row.errors, row.nested
                    )?;
                }
                write!(out, "]")?;
            }
            writeln!(out, "}}")?;
        } else {
            if timeline {
                writeln!(out, "event\tkind\tbytes\terrors\tnested")?;
                for (id, kind, row) in &self.timeline {
                    writeln!(
                        out,
                        "{id}\t{kind}\t{}\t{}\t{}",
                        row.bytes, row.errors, row.nested
                    )?;
                }
            } else {
                writeln!(out, "kind\tevents\tbytes\terrors\tnested")?;
                for (kind, row) in &self.kinds {
                    writeln!(
                        out,
                        "{kind}\t{}\t{}\t{}\t{}",
                        row.events, row.bytes, row.errors, row.nested
                    )?;
                }
            }
            writeln!(
                out,
                "{} events, {} bytes, {} errors, {} nested events",
                n.events, n.bytes, n.errors, n.nested
            )?;
        }
        out.flush()
    }
}

fn report(op: &str, path: &OsString, options: &[OsString], mut json: bool) -> Result<u8> {
    let export = op == "export";
    let timeline = op != "stats";
    let mut output = None;
    let mut from = None;
    let mut limit = None;
    let mut options = options.iter();
    while let Some(option) = options.next() {
        match option.to_str() {
            Some("--redacted") if export && !json => json = true,
            Some("--json") if !export && !json => json = true,
            Some("-o") if export && output.is_none() => {
                output = Some(options.next().ok_or_else(bad_args)?)
            }
            Some("--from") if op == "timeline" && from.is_none() => {
                from = Some(positive(options.next().ok_or_else(bad_args)?, "--from")?)
            }
            Some("--limit") if op == "timeline" && limit.is_none() => {
                limit = Some(positive(options.next().ok_or_else(bad_args)?, "--limit")?)
            }
            _ => return Err(bad_args()),
        }
    }
    if export && !json {
        return Err("trace export requires --redacted".into());
    }
    // Validate the complete recording, even outside the visible page. Retain
    // only counters and the requested metadata before opening an output file.
    let mut input = Events::open(path)?;
    let mut report = Report::default();
    while let Some(Event { kind, counts, .. }) = input.read()? {
        report.total.add(&counts);
        if let Some(totals) = report.kinds.get_mut(kind) {
            totals.add(&counts);
        } else {
            report.kinds.insert(Rc::from(kind), counts);
        }
        if timeline
            && report.total.events >= from.unwrap_or(1)
            && report.timeline.len() < limit.unwrap_or(usize::MAX)
        {
            // Store a reference to one of a fixed number of validated tags.
            let (tag, _) = report.kinds.get_key_value(kind).unwrap();
            report
                .timeline
                .push((report.total.events, Rc::clone(tag), counts));
        }
    }
    if let Some(destination) = output {
        let file =
            File::create_new(destination).map_err(|e| format!("cannot create export: {e}"))?;
        report.write(file, json, timeline)
    } else {
        report.write(io::stdout().lock(), json, timeline)
    }
    .map_err(|e| e.to_string())?;
    Ok(0)
}

// A portable replay checkpoint is a validated position, not a serialized
// native stack. Replaying the prefix reconstructs state and detects changes
// in the program before returning control to the debugger.
fn digest(path: &OsString) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut reader = File::open(path).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    io::copy(&mut reader, &mut hash).map_err(|e| e.to_string())?;
    Ok(format!("{:x}", hash.finalize()))
}

pub(super) fn checkpoint(path: &OsString, event: usize, dest: &OsString) -> Result<u8> {
    let mut log = Events::open(path)?;
    while log.read()?.is_some() {}
    if event > log.count {
        return Err(format!("event {event} exceeds {} events", log.count));
    }
    let record = format!("krygo-checkpoint 1\n{}\n{event}\n", digest(path)?);
    super::create_output(std::path::Path::new(dest), |f| {
        f.write_all(record.as_bytes())
    })
    .map_err(|e| e.to_string())?;
    println!("checkpoint before event {event}");
    Ok(0)
}

pub(super) fn resume(path: &OsString, checkpoint: &OsString) -> Result<usize> {
    let text = std::fs::read_to_string(checkpoint).map_err(|e| e.to_string())?;
    let mut fields = text.lines();
    if fields.next() != Some("krygo-checkpoint 1") || fields.next() != Some(&digest(path)?) {
        return Err("checkpoint does not match this trace".to_string());
    }
    let id = positive(OsStr::new(fields.next().unwrap_or_default()), "--resume")?;
    if fields.next().is_some() {
        return Err("invalid checkpoint".into());
    }
    let mut events = Events::open(path)?;
    events.verify()?;
    if id > events.count {
        return Err("checkpoint past end of trace".into());
    }
    Ok(id)
}
pub(super) fn first_difference(path: &OsString, other: &OsString) -> Result<usize> {
    let mut a = Events::open(path)?;
    let mut b = Events::open(other)?;
    let mut first = None;
    loop {
        let n = a.count + 1;
        let left = a.read()?;
        let right = b.read()?;
        if left != right && first.is_none() {
            if left.is_none() {
                return Err("first trace ends before divergence. Replay the longer trace".into());
            }
            first = Some(n);
        }
        if left.is_none() && right.is_none() {
            break;
        }
    }
    first.ok_or_else(|| "traces match".into())
}

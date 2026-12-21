//! Read v1 recordings without loading a compiler, running code or accessing grants.
use super::{bad_args, Result};
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Lines, Write},
};
include!("runtime/trace_results.rs");

struct Events {
    lines: Lines<BufReader<File>>,
    count: usize,
    ended: bool,
}

#[derive(Default, PartialEq)]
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
struct Event {
    kind: String,
    value: String,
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
impl Events {
    fn open(path: &OsString) -> Result<Self> {
        let mut lines = BufReader::new(File::open(path).map_err(|e| e.to_string())?).lines();
        if lines
            .next()
            .transpose()
            .map_err(|e| e.to_string())?
            .as_deref()
            != Some("krygo-trace 1")
        {
            return Err("invalid or unsupported trace header".into());
        }
        Ok(Self {
            lines,
            count: 0,
            ended: false,
        })
    }
    fn read(&mut self) -> Result<Option<Event>> {
        if self.ended {
            return Ok(None);
        }
        let bad = || format!("malformed trace event {}", self.count + 1);
        let line = self
            .lines
            .next()
            .ok_or("trace missing end marker")?
            .map_err(|_| bad())?;
        let (kind, hex) = line.split_once('\t').ok_or_else(bad)?;
        if hex.len() % 2 != 0 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(bad());
        }
        let mut bytes = Vec::with_capacity(hex.len() / 2);
        for i in (0..hex.len()).step_by(2) {
            bytes.push(u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| bad())?);
        }
        let value = String::from_utf8(bytes).map_err(|_| bad())?;
        let mut counts = Counts {
            events: 1,
            bytes: value.len() as u64,
            ..Counts::default()
        };
        if !valid(kind, &value, 0, &mut counts) {
            return Err(bad());
        }
        if kind == "end" {
            if self.lines.next().is_some() {
                return Err("unexpected data after trace terminator".into());
            }
            self.ended = true;
            return Ok(None);
        }
        self.count += 1;
        Ok(Some(Event {
            kind: kind.into(),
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
    loop {
        let next = a.read()?;
        if let Some(b) = second.as_mut() {
            let other = b.read()?;
            if next != other {
                let tag = |x: Option<Event>| x.map_or_else(|| "end".into(), |v| v.kind);
                return Err(format!(
                    "first difference at event {} ({} vs {})",
                    a.count.max(b.count),
                    tag(next),
                    tag(other)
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
            println!("{}\t{kind}\t{display}", a.count)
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
    kinds: BTreeMap<String, Counts>,
    timeline: Vec<(usize, String, Counts)>,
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
        report.kinds.entry(kind.clone()).or_default().add(&counts);
        if timeline
            && input.count >= from.unwrap_or(1)
            && report.timeline.len() < limit.unwrap_or(usize::MAX)
        {
            report.timeline.push((input.count, kind, counts));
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

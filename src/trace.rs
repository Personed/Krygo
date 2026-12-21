//! Read v1 recordings without loading a compiler, running code or accessing grants.
use super::{bad_args, Result};
use std::{
    ffi::OsString,
    fs::File,
    io::{BufRead, BufReader, Lines},
};
struct Events {
    lines: Lines<BufReader<File>>,
    count: usize,
    ended: bool,
}
fn frame(text: &str) -> Option<(&str, &str)> {
    let (size, rest) = text.split_once(':')?;
    let n = size.parse::<usize>().ok()?;
    Some((rest.get(..n)?, rest.get(n..)?))
}
fn valid(tag: &str, mut data: &str, depth: u8) -> bool {
    if depth > 64 {
        return false;
    }
    let args = match tag {
        "end" => return depth == 0 && data.is_empty(),
        "in" | "out" => return true,
        "clock" => {
            return data.parse::<i64>().is_ok_and(|n| n >= 0)
                && data.bytes().all(|b| b.is_ascii_digit())
        }
        "task.batch" => {
            return matches!(data.split(':').collect::<Vec<_>>().as_slice(),["batch"|"try_map",count,limit] if count.parse::<usize>().is_ok() && limit.parse::<i64>().is_ok())
        }
        "task.item" => {
            while !data.is_empty() {
                let Some((kind, rest)) = data.split_once('\t') else {
                    return false;
                };
                let Some((value, next)) = frame(rest) else {
                    return false;
                };
                if !valid(kind, value, depth + 1) {
                    return false;
                }
                data = next;
            }
            return true;
        }
        "fs.read" | "fs.exists" | "server.reply" => 1,
        "fs.write" | "fs.create" | "http.get" | "http.post" | "server.bind" => 2,
        "server.request" => 0,
        _ => return false,
    };
    for _ in 0..args {
        let Some((_, next)) = frame(data) else {
            return false;
        };
        data = next;
    }
    if data.starts_with('-') {
        return true;
    }
    let Some(value) = data.strip_prefix('+') else {
        return false;
    };
    match tag {
        "fs.exists" => matches!(value, "true" | "false"),
        "fs.write" | "fs.create" | "server.bind" => value.is_empty(),
        "http.get" | "http.post" => value
            .rsplit_once('\n')
            .is_some_and(|(_, s)| matches!(s.parse::<u16>(), Ok(100..=599))),
        _ => true,
    }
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
    fn read(&mut self) -> Result<Option<(String, String)>> {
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
        if !valid(kind, &value, 0) {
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
        Ok(Some((kind.into(), value)))
    }
}
pub(super) fn run(args: &[OsString]) -> Result<u8> {
    let [op, path, rest @ ..] = args else {
        return Err(bad_args());
    };
    let (inspect, reveal, mut second) = match (op.to_str(), rest) {
        (Some("inspect"), []) => (true, false, None),
        (Some("inspect"), [flag]) if flag == "--show-values" => (true, true, None),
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
                let tag = |x: Option<(String, String)>| x.map_or_else(|| "end".into(), |v| v.0);
                return Err(format!(
                    "first difference at event {} ({} vs {})",
                    a.count.max(b.count),
                    tag(next),
                    tag(other)
                ));
            }
        }
        let Some((kind, value)) = next else { break };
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

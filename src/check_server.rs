//! Requests and responses are sequential so an editor can apply backpressure
//! on stdio. There is no listening socket or execution command.
use super::incremental::Cache;
use super::{
    bad_args, diagnostic_json, fs, json_string, manifest, path_error, OsString, Path, Result,
};
use krygo::{Backend, CompilerSession};
use std::fmt::Write as _;
use std::io::{self, BufRead, Read, Write};

const MAX_SOURCE: usize = 64 * 1024 * 1024;

pub(super) fn run(args: &[OsString]) -> Result<u8> {
    let (args, dir) = match args {
        [args @ .., flag, dir] if flag == "--incremental" => (args, Some(Path::new(dir))),
        _ => (args, None),
    };
    let path = match args {
        [] => Path::new(""),
        [path] if !path.to_string_lossy().starts_with('-') => Path::new(path),
        _ => return Err(bad_args()),
    };
    let mut cache = Cache::open(dir, true)?;
    serve(path, &mut cache, io::stdin().lock(), io::stdout().lock()).map_err(|e| e.to_string())?;
    cache.finish()?;
    Ok(0)
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "expected check or wasm and an optional UTF-8 byte count up to 67108864",
    )
}

fn serve(
    path: &Path,
    cache: &mut Cache,
    mut reader: impl BufRead,
    mut writer: impl Write,
) -> io::Result<()> {
    let mut session = CompilerSession::default();
    loop {
        let mut header = String::new();
        if reader.by_ref().take(64).read_line(&mut header)? == 0 {
            session.persist(cache);
            return Ok(());
        }
        let line = header.strip_suffix('\n').ok_or_else(invalid)?;
        let line = line.strip_suffix('\r').unwrap_or(line);
        let (op, size) = line
            .split_once(' ')
            .map_or((line, None), |(op, size)| (op, Some(size)));
        if !matches!(op, "check" | "wasm") {
            return Err(invalid());
        }
        let source = if let Some(n) = size {
            if !n.bytes().all(|b| b.is_ascii_digit()) {
                return Err(invalid());
            }
            let n = n
                .parse::<usize>()
                .ok()
                .filter(|n| *n <= MAX_SOURCE)
                .ok_or_else(invalid)?;
            let mut bytes = vec![0; n];
            reader.read_exact(&mut bytes)?;
            Some(String::from_utf8(bytes).map_err(|_| invalid())?)
        } else {
            None
        };
        let response = request(&mut session, cache, path, source, op == "wasm")
            .unwrap_or_else(|e| format!(r#"{{"ok":false,"message":{}}}"#, json_string(&e)));
        writeln!(writer, "{response}")?;
        writer.flush()?;
    }
}

fn request(
    session: &mut CompilerSession,
    cache: &mut Cache,
    path: &Path,
    source: Option<String>,
    wasm: bool,
) -> Result<String> {
    // Re-read the manifest and enforce the same package and symlink checks
    // as one-shot compilation even for an unchanged graph.
    let project = manifest::Project::open(path)?;
    let file = &project.entry;
    let root = file.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let source = match source {
        Some(text) => text,
        None => fs::read_to_string(file).map_err(|e| path_error(file, e))?,
    };
    let mut paths = vec![file.to_owned()];
    let checked = session.check_cached(
        root,
        &source,
        &project.packages(),
        |name, buf| {
            let path = project.module(name)?;
            let mut file = fs::File::open(&path).map_err(|e| path_error(&path, e))?;
            if buf.capacity() == 0 {
                if let Ok(metadata) = file.metadata() {
                    buf.reserve((metadata.len().min(MAX_SOURCE as u64) as usize) + 1)
                }
            }
            file.read_to_end(buf).map_err(|e| path_error(&path, e))?;
            paths.push(path);
            Ok(())
        },
        cache,
    );
    let program = match checked {
        Ok(p) => p,
        Err(d) => return Ok(diagnostic_json(&paths[d.at.file], &d)),
    };
    let mut output = format!(
        r#"{{"ok":true,"reused":{},"bodies":{}"#,
        program.reused, program.bodies
    );
    if wasm {
        let binary = match program.binary(Backend::Wasm, cache) {
            Ok(b) => b,
            Err(d) => return Ok(diagnostic_json(&paths[d.at.file], &d)),
        };
        output.push_str(r#","wasm":""#);
        output.reserve(binary.bytes.len() * 2 + 2);
        for byte in binary.bytes {
            write!(output, "{byte:02x}").unwrap();
        }
        output.push('"');
    }
    output.push('}');
    Ok(output)
}

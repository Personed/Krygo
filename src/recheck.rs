//! Reuse a successful project check only when every declaration still
//! matches. Parameter and return types, generic bounds, visibility, imports
//! and effects are explicit in Krygo. A function body cannot change them.
//! Keep digests and parser-confirmed byte ranges, never source text or IR.
use crate::{ast::Module, check, is_identifier, lex, parse, project, Result};
use sha2::{Digest, Sha256};

/// A fresh successful check or a hit on the entire previous graph.
/// The caller owns the trusted cache and keys it by compiler, entry and aliases.
pub enum CheckUpdate {
    Reused,
    Checked {
        record: Vec<u8>,
        checked: usize,
        reused: usize,
    },
}

type Loader<'a> = dyn FnMut(usize, &str) -> std::result::Result<String, String> + 'a;

// Each record follows loader order. Store the logical key, both digests,
// then length-prefixed spans. Encode the distances between successive
// boundaries. Each short declaration needs only two bytes.
fn analyze(id: usize, name: &str, source: &str, out: &mut Vec<u8>) -> Result<(Module, [u8; 32])> {
    let mut spans = Vec::new();
    let module = parse::parse(lex::tokens(source, id)?, None, Some(&mut spans))?;
    let mut interface = Sha256::new();
    out.extend_from_slice(name.as_bytes());
    out.push(0);
    out.extend_from_slice(&Sha256::digest(source.as_bytes()));
    let start_record = out.len();
    out.resize(start_record + 40, 0);
    let mut previous = 0;
    for &(start, end) in &spans {
        let chunk = &source.as_bytes()[previous..start];
        interface.update((chunk.len() as u64).to_le_bytes());
        interface.update(chunk);
        distance(out, start - previous);
        distance(out, end - start);
        previous = end;
    }
    let tail = &source.as_bytes()[previous..];
    interface.update((tail.len() as u64).to_le_bytes());
    interface.update(tail);
    let signature: [u8; 32] = interface.finalize().into();
    let size = (out.len() - start_record - 40) as u64;
    out[start_record..start_record + 32].copy_from_slice(&signature);
    out[start_record + 32..start_record + 40].copy_from_slice(&size.to_le_bytes());
    Ok((module, signature))
}

fn take<'a>(input: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let part = input.get(..n)?;
    *input = &input[n..];
    Some(part)
}

fn distance(out: &mut Vec<u8>, n: usize) {
    if n < 255 {
        out.push(n as u8);
    } else {
        out.push(255);
        out.extend_from_slice(&(n as u64).to_le_bytes());
    }
}

fn next_distance(input: &mut &[u8]) -> Option<usize> {
    match take(input, 1)?[0] {
        255 => number(input),
        n => Some(n as usize),
    }
}

fn number(input: &mut &[u8]) -> Option<usize> {
    u64::from_le_bytes(take(input, 8)?.try_into().ok()?)
        .try_into()
        .ok()
}

fn outline(text: &str, mut spans: &[u8]) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut at = 0usize;
    while !spans.is_empty() {
        let start = at.checked_add(next_distance(&mut spans)?)?;
        let end = start.checked_add(next_distance(&mut spans)?)?;
        if end <= start
            || text.as_bytes().get(start) != Some(&b'{')
            || text.as_bytes().get(end - 1) != Some(&b'}')
        {
            return None;
        }
        out.push_str(text.get(at..start)?);
        out.push_str("{}");
        at = end;
    }
    out.push_str(text.get(at..)?);
    Some(out)
}

// If metadata is missing, an import moved, or any declaration changed,
// fall back to ordinary discovery. In particular, never diagnose errors
// using the obsolete graph or offsets from abbreviated sources.
fn try_previous(
    root: &str,
    source: &str,
    packages: &[String],
    load: &mut Loader<'_>,
    mut input: &[u8],
) -> Option<Result<CheckUpdate>> {
    let mut files = Vec::new();
    let mut reused = Vec::new();
    let original = input;
    let count = number(&mut input)?;
    let mut record = Vec::new();
    let mut checked = 0;
    while !input.is_empty() {
        let row = input;
        let len = input.iter().position(|&x| x == 0)?;
        let name = std::str::from_utf8(take(&mut input, len)?).ok()?;
        take(&mut input, 1)?;
        let digest = take(&mut input, 32)?;
        let signature = take(&mut input, 32)?;
        let len = number(&mut input)?;
        let spans = take(&mut input, len)?;
        let id = files.len();
        let text = if id == 0 {
            if name != root {
                return None;
            }
            source.to_owned()
        } else {
            if !name.split("::").all(is_identifier) {
                return None;
            }
            load(id, name).ok()?
        };
        let same = Sha256::digest(text.as_bytes())[..] == *digest;
        let parsed = if same {
            if checked != 0 {
                record.extend_from_slice(&row[..row.len() - input.len()]);
            }
            None
        } else {
            if checked == 0 {
                record.reserve(original.len());
                record.extend_from_slice(&original[..original.len() - row.len()]);
            }
            let (module, new) = analyze(id, name, &text, &mut record).ok()?;
            if new != signature {
                return None;
            }
            checked += 1;
            Some(module)
        };
        reused.push(same);
        files.push((name, text, spans, parsed));
    }
    if files.is_empty() || files.len() != count {
        return None;
    }
    if checked == 0 {
        return Some(Ok(CheckUpdate::Reused));
    }
    // Resolve all names with the same IDs, including private declarations
    // and collisions between unrelated libraries. Only changed modules
    // supply bodies to the checker. A mismatch forces a fresh traversal.
    let mut pending = files.into_iter();
    let (module, access) = project::collect_with(root, packages, &mut |id, key, at| {
        let invalid = || at.error("E080", "invalid cached declaration range");
        let (name, text, spans, parsed) = pending.next().ok_or_else(invalid)?;
        if name != key {
            return Err(invalid());
        }
        if let Some(m) = parsed {
            return Ok(m);
        }
        let headers = outline(&text, spans).ok_or_else(invalid)?;
        parse::module(lex::tokens(&headers, id)?)
    })
    .ok()?;
    if pending.next().is_some() {
        return None;
    }
    Some(
        check::check_only(&module, access, &reused).map(|_| CheckUpdate::Checked {
            record,
            checked,
            reused: reused.len() - checked,
        }),
    )
}

/// Check an entry and all its imports. The loader receives the one-based
/// file ID and logical name. If the interface changed, discovery starts
/// again at file 1 and the loader must replace any earlier file mapping.
pub fn check_incremental(
    root: &str,
    source: &str,
    packages: &[String],
    mut load: impl FnMut(usize, &str) -> std::result::Result<String, String>,
    previous: Option<&[u8]>,
) -> Result<CheckUpdate> {
    if let Some(result) = previous.and_then(|p| try_previous(root, source, packages, &mut load, p))
    {
        return result;
    }
    let mut record = vec![0; 8];
    let mut checked = 0;
    let (module, access) = project::collect_with(root, packages, &mut |id, key, at| {
        let imported;
        let text = if id == 0 {
            source
        } else {
            imported = load(id, key)
                .map_err(|msg| at.error("E080", format!("cannot import '{key}': {msg}")))?;
            &imported
        };
        checked += 1;
        analyze(id, key, text, &mut record).map(|(m, _)| m)
    })?;
    check::check_only(&module, access, &[])?;
    record[..8].copy_from_slice(&(checked as u64).to_le_bytes());
    Ok(CheckUpdate::Checked {
        record,
        checked,
        reused: 0,
    })
}

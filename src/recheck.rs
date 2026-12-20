//! Successful incremental checks store source fingerprints and parser-confirmed
//! boundaries, never source text or a serialized copy of the compiler's IR.
use crate::{
    ast::{self, Module},
    check, is_identifier, lex,
    parse::{self, Span},
    project, Result,
};
use sha2::{Digest, Sha256};
use std::{borrow::Cow, collections::HashSet};

pub enum CheckUpdate {
    Reused,
    Checked {
        record: Vec<u8>,
        checked: usize,
        bodies: usize,
        reused: usize,
    },
}
type Hash = [u8; 32];
type Loader<'a> = dyn FnMut(usize, &str) -> std::result::Result<String, String> + 'a;

fn hash(data: &[u8]) -> Hash {
    Sha256::digest(data).into()
}
fn field(d: &mut Sha256, data: &[u8]) {
    d.update((data.len() as u64).to_le_bytes());
    d.update(data);
}
fn take<'a>(input: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let result = input.get(..n)?;
    *input = &input[n..];
    Some(result)
}
fn number(bytes: &mut Vec<u8>, n: usize) {
    if n < 255 {
        bytes.push(n as u8);
    } else {
        bytes.push(255);
        bytes.extend_from_slice(&(n as u64).to_le_bytes());
    }
}
fn read_number(input: &mut &[u8]) -> Option<usize> {
    match take(input, 1)?[0] {
        255 => u64::from_le_bytes(take(input, 8)?.try_into().ok()?)
            .try_into()
            .ok(),
        n => Some(n as usize),
    }
}

// A file with many small functions should not require a digest per body.
// Partition bodies by row and column. A change must affect both its row
// and its column. Crossings from simultaneous edits may cause extra checks,
// but can never hide a changed body. Small modules use direct fingerprints.
fn fingerprints(text: &str, spans: &[Span]) -> Vec<Hash> {
    let width = width(spans.len());
    let mut groups = vec![Sha256::new(); group_count(spans.len(), width)];
    for (i, span) in spans.iter().enumerate() {
        let body = &text.as_bytes()[span.start..span.end];
        if width == 0 {
            groups[i].update(body);
        } else {
            field(&mut groups[i % width], body);
            field(&mut groups[width + i / width], body);
        }
    }
    groups.into_iter().map(|h| h.finalize().into()).collect()
}
fn width(n: usize) -> usize {
    if n < 6 {
        0
    } else {
        (n as f64).sqrt().ceil() as usize
    }
}
fn group_count(n: usize, width: usize) -> usize {
    if width == 0 {
        n
    } else {
        width + n.div_ceil(width)
    }
}

fn interface(text: &str, spans: &[Span]) -> Option<Hash> {
    let mut d = Sha256::new();
    let mut prev = 0;
    for span in spans {
        field(&mut d, text.get(prev..span.start)?.as_bytes());
        prev = span.end;
    }
    field(&mut d, text.get(prev..)?.as_bytes());
    Some(d.finalize().into())
}

// Imports, types, extern declarations, visibility and function names must
// stay identical before narrowing a signature change to reverse imports.
fn namespace(text: &str, spans: &[Span], module: &Module) -> Hash {
    let mut d = Sha256::new();
    let mut prev = 0;
    for span in spans {
        field(&mut d, &text.as_bytes()[prev..span.declaration]);
        prev = span.end;
    }
    field(&mut d, &text.as_bytes()[prev..]);
    for f in &module.functions {
        d.update([u8::from(f.exported)]);
        field(&mut d, f.name.text.as_bytes());
    }
    d.finalize().into()
}

fn scalar_signature(f: &ast::Function) -> bool {
    let primitive = |s: &ast::Spec| {
        s.args.is_empty()
            && matches!(
                s.name.text.as_str(),
                "Int" | "String" | "Bool" | "Float" | "Unit"
            )
    };
    f.foreign.is_none()
        && f.generics.is_empty()
        && f.params.iter().all(|(_, s)| primitive(s))
        && f.result.as_ref().map_or(true, primitive)
}

// Only use this spelling if it matched the parser at index creation.
fn header_name<'a>(text: &'a str, span: &Span) -> Option<&'a str> {
    text.get(span.declaration..span.start)?
        .split_once('(')?
        .0
        .split_whitespace()
        .next_back()
}

const GENERAL: u8 = 0;
const SCALAR: u8 = 1;
const SCALAR_LEAF: u8 = 2;

struct Index {
    kind: u8,
    interface: Hash,
    namespace: Hash,
    len: usize,
    spans: Vec<Span>,
    groups: Vec<Hash>,
}
impl Index {
    fn new(text: &str, spans: Vec<Span>, m: &Module) -> Self {
        let kind = if !m.data.is_empty() || !m.functions.iter().all(scalar_signature) {
            GENERAL
        } else if m.imports.is_empty()
            && m.tests.is_empty()
            && spans
                .iter()
                .zip(&m.functions)
                .all(|(s, f)| header_name(text, s) == Some(&f.name.text))
        {
            SCALAR_LEAF
        } else {
            SCALAR
        };
        Self {
            kind,
            interface: interface(text, &spans).unwrap(),
            namespace: namespace(text, &spans, m),
            len: text.len(),
            groups: fingerprints(text, &spans),
            spans,
        }
    }
    fn encode(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(80 + self.spans.len() * 3 + self.groups.len() * 32);
        data.extend_from_slice(&self.interface);
        data.extend_from_slice(&self.namespace);
        data.push(self.kind);
        number(&mut data, self.len);
        number(&mut data, self.spans.len());
        // Repeated declaration layouts take one run instead of three
        // offsets per function. Cap each run to bound decoding work.
        let mut prev = 0;
        let mut last = (0, 0, 0);
        let mut run = 0;
        for span in &self.spans {
            let layout = (
                span.declaration - prev,
                span.start - span.declaration,
                span.end - span.start,
            );
            if last == layout && data[run] < 64 {
                data[run] += 1;
            } else {
                run = data.len();
                data.push(1);
                number(&mut data, layout.0);
                number(&mut data, layout.1);
                number(&mut data, layout.2);
                last = layout;
            }
            prev = span.end;
        }
        for h in &self.groups {
            data.extend_from_slice(h);
        }
        data
    }
    fn decode(mut data: &[u8]) -> Option<Self> {
        let interface = take(&mut data, 32)?.try_into().ok()?;
        let namespace = take(&mut data, 32)?.try_into().ok()?;
        let kind = take(&mut data, 1)?[0];
        if kind > SCALAR_LEAF {
            return None;
        }
        let len = read_number(&mut data)?;
        let n = read_number(&mut data)?;
        if n > data.len().saturating_mul(16) || n > len / 2 {
            return None;
        }
        let mut spans = Vec::with_capacity(n.min(4096));
        let mut prev = 0usize;
        while spans.len() < n {
            let run = usize::from(take(&mut data, 1)?[0]);
            let gap = read_number(&mut data)?;
            let header = read_number(&mut data)?;
            let body = read_number(&mut data)?;
            if !(1..=64).contains(&run) || run > n - spans.len() || header == 0 || body < 2 {
                return None;
            }
            for _ in 0..run {
                let declaration = prev.checked_add(gap)?;
                let start = declaration.checked_add(header)?;
                let end = start.checked_add(body)?;
                if end > len {
                    return None;
                }
                spans.push(Span {
                    declaration,
                    start,
                    end,
                });
                prev = end;
            }
        }
        if data.len() != group_count(n, width(n)) * 32 {
            return None;
        }
        let groups = data
            .chunks_exact(32)
            .map(|h| h.try_into().unwrap())
            .collect();
        Some(Self {
            kind,
            interface,
            namespace,
            len,
            spans,
            groups,
        })
    }

    // Try relocating the suffix after a single insertion or deletion.
    // A brace is only a hint. Verify every header, then parse each changed
    // block in full. Ambiguous boundaries fall back to the ordinary parser.
    fn relocate(&mut self, text: &str) -> Option<()> {
        let delta = isize::try_from(text.len())
            .ok()?
            .checked_sub(isize::try_from(self.len).ok()?)?;
        let i = self
            .spans
            .iter()
            .position(|s| text.as_bytes().get(s.end - 1) != Some(&b'}'))?;
        let end = self.spans[i].end.checked_add_signed(delta)?;
        if end <= self.spans[i].start || text.as_bytes().get(end - 1) != Some(&b'}') {
            return None;
        }
        self.spans[i].end = end;
        for span in &mut self.spans[i + 1..] {
            span.declaration = span.declaration.checked_add_signed(delta)?;
            span.start = span.start.checked_add_signed(delta)?;
            span.end = span.end.checked_add_signed(delta)?;
        }
        Some(())
    }

    fn update(&mut self, id: usize, text: &str) -> Option<Vec<(usize, ast::Block)>> {
        let aligned = self.len == text.len() || self.relocate(text).is_some();
        if !aligned || interface(text, &self.spans) != Some(self.interface) {
            let mut spans = Vec::new();
            parse::parse(lex::tokens(text, id).ok()?, None, Some(&mut spans)).ok()?;
            if spans.len() != self.spans.len() || interface(text, &spans)? != self.interface {
                return None;
            }
            self.spans = spans;
        }
        self.len = text.len();
        let groups = fingerprints(text, &self.spans);
        let dirty = |i: usize| groups[i] != self.groups[i];
        let w = width(self.spans.len());
        let mut edits = vec![];
        for (i, span) in self.spans.iter().enumerate() {
            let affected = if w == 0 {
                dirty(i)
            } else {
                dirty(i % w) && dirty(w + i / w)
            };
            if affected {
                let src = text.get(span.start..span.end)?;
                let body = parse::isolated_body(lex::tokens(src, id).ok()?)?;
                edits.push((i, body));
            }
        }
        self.groups = groups;
        Some(edits)
    }

    fn outline(&self, text: &str) -> Option<String> {
        let mut out = String::with_capacity(text.len());
        let mut prev = 0;
        for span in &self.spans {
            out.push_str(text.get(prev..span.start)?);
            out.push_str("{}");
            prev = span.end;
        }
        out.push_str(text.get(prev..)?);
        Some(out)
    }
}

struct File<'a> {
    name: Cow<'a, str>,
    digest: Hash,
    index: Cow<'a, [u8]>,
}
fn record(files: &[File<'_>]) -> Vec<u8> {
    let mut data = Vec::with_capacity(
        files
            .iter()
            .map(|f| f.name.len() + f.index.len() + 52)
            .sum(),
    );
    number(&mut data, files.len());
    for f in files {
        number(&mut data, f.name.len());
        data.extend_from_slice(f.name.as_bytes());
        data.extend_from_slice(&f.digest);
    }
    for f in files {
        number(&mut data, f.index.len());
        data.extend_from_slice(&f.index);
    }
    data
}
fn entry<'a>(input: &mut &'a [u8]) -> Option<(&'a str, Hash)> {
    let size = read_number(input)?;
    let name = std::str::from_utf8(take(input, size)?).ok()?;
    Some((name, take(input, 32)?.try_into().ok()?))
}
fn directory<'a>(root: &str, mut input: &'a [u8]) -> Option<Vec<File<'a>>> {
    let count = read_number(&mut input)?;
    if count == 0 || count > input.len() / 33 {
        return None;
    }
    let mut files = Vec::with_capacity(count.min(512));
    for id in 0..count {
        let (name, digest) = entry(&mut input)?;
        if (id == 0 && name != root) || (id != 0 && !name.split("::").all(is_identifier)) {
            return None;
        }
        files.push(File {
            name: Cow::Borrowed(name),
            digest,
            index: Cow::Borrowed(&[]),
        });
    }
    for f in &mut files {
        let size = read_number(&mut input)?;
        f.index = Cow::Borrowed(take(&mut input, size)?);
    }
    input.is_empty().then_some(files)
}

/// Read just the directory when every file in the observed graph matches.
pub fn check_unchanged(
    root: &str,
    source: &str,
    mut input: &[u8],
    mut load: impl FnMut(usize, &str) -> std::result::Result<String, String>,
) -> bool {
    let Some(count) = read_number(&mut input) else {
        return false;
    };
    count > 0
        && (0..count).all(|id| {
            let Some((name, digest)) = entry(&mut input) else {
                return false;
            };
            if id == 0 {
                name == root && hash(source.as_bytes()) == digest
            } else {
                name.split("::").all(is_identifier)
                    && load(id, name).is_ok_and(|s| hash(s.as_bytes()) == digest)
            }
        })
}

// A parameter-only expression cannot refer to a module. Check the actual
// declaration in isolation only for primitive signatures. All other edits
// are checked with full module resolution below.
fn standalone(text: &str, span: Span, body: &ast::Block) -> Option<()> {
    let src = text.get(span.declaration..span.end)?;
    let (m, access) = project::collect("", src, &[], &mut |_| Err(String::new())).ok()?;
    let [f] = m.functions.as_slice() else {
        return None;
    };
    if !scalar_signature(f) {
        return None;
    }
    fn local(e: &ast::Expr, f: &ast::Function) -> bool {
        use ast::Kind::*;
        match &e.kind {
            Int(_) | Float(_) | Bool(_) => true,
            Text(s) => !s.contains('{'),
            Var(n) => f.params.iter().any(|(p, _)| p.text == n.text),
            Unary(_, x) => local(x, f),
            Binary(a, _, b) => local(a, f) && local(b, f),
            _ => false,
        }
    }
    if !body
        .iter()
        .all(|s| matches!(s,ast::Stmt::Return(_,e)|ast::Stmt::Do(e) if local(e,f)))
    {
        return None;
    }
    check::check_only(&m, access).ok()?;
    Some(())
}

// File numbering follows discovery, whereas merged signatures follow
// postorder. Associate functions and tests in their original lexical order.
fn body_order(m: &Module, id: usize) -> Vec<Option<usize>> {
    let mut order = Vec::new();
    for (i, f) in m.functions.iter().enumerate() {
        if f.name.at.file == id && f.foreign.is_none() {
            order.push((f.name.at.line, f.name.at.column, Some(i)));
        }
    }
    for (t, _) in &m.tests {
        if t.at.file == id {
            order.push((t.at.line, t.at.column, None));
        }
    }
    order.sort_unstable();
    order.into_iter().map(|x| x.2).collect()
}

fn previous(
    root: &str,
    source: &str,
    packages: &[String],
    load: &mut Loader<'_>,
    mut files: Vec<File<'_>>,
) -> Option<CheckUpdate> {
    let mut texts = Vec::with_capacity(files.len());
    let mut edits = Vec::new();
    let mut changed = 0;
    let mut bodies = 0;
    for (id, f) in files.iter_mut().enumerate() {
        let text = if id == 0 {
            Cow::Borrowed(source)
        } else {
            Cow::Owned(load(id, &f.name).ok()?)
        };
        let digest = hash(text.as_bytes());
        if digest != f.digest {
            let mut index = Index::decode(&f.index)?;
            let blocks = index.update(id, &text)?;
            if blocks.is_empty() {
                return None;
            }
            bodies += blocks.len();
            changed += 1;
            let mut pending = Vec::new();
            for (i, body) in blocks {
                if standalone(&text, index.spans[i], &body).is_none() {
                    pending.push((i, body));
                }
            }
            if !pending.is_empty() {
                edits.push((id, pending));
            }
            f.digest = digest;
            f.index = Cow::Owned(index.encode());
        }
        texts.push(text);
    }
    if changed == 0 {
        return Some(CheckUpdate::Reused);
    }
    if !edits.is_empty() {
        // In a graph with only scalar signatures, a leaf can contribute
        // only its function names. Keep the entire leaf for any spelling
        // used by an edited module, including aliases and callbacks.
        // Empty leaves still keep their import edges and discovery IDs.
        let mut words = HashSet::new();
        let scalar = files
            .iter()
            .all(|f| matches!(f.index.get(64), Some(&SCALAR | &SCALAR_LEAF)));
        if scalar {
            for (id, _) in &edits {
                for token in lex::tokens(&texts[*id], *id).ok()? {
                    if token.tag == lex::Tag::Word {
                        words.insert(token.value);
                    }
                }
            }
        }
        let (m, access) = project::collect_with(root, packages, &mut |id, name, at| {
            let invalid = || at.error("E080", "invalid cached outline");
            let file = files
                .get(id)
                .filter(|f| f.name == name)
                .ok_or_else(invalid)?;
            let index = Index::decode(&file.index).ok_or_else(invalid)?;
            if scalar
                && id != 0
                && index.kind == SCALAR_LEAF
                && !edits.iter().any(|(edited, _)| *edited == id)
                && index
                    .spans
                    .iter()
                    .all(|s| header_name(&texts[id], s).is_some_and(|n| !words.contains(n)))
            {
                return Ok(Module::default());
            }
            let headers = index.outline(&texts[id]).ok_or_else(invalid)?;
            parse::module(lex::tokens(&headers, id)?)
        })
        .ok()?;
        let symbols = check::Symbols::collect(&m, access, crate::Target::Check).ok()?;
        for (id, blocks) in edits {
            let order = body_order(&m, id);
            for (i, body) in blocks {
                let at = crate::Pos {
                    file: id,
                    line: 1,
                    column: 1,
                };
                check::check_body(&symbols, *order.get(i)?, at, &body).ok()?;
            }
        }
    }
    Some(CheckUpdate::Checked {
        record: record(&files),
        checked: changed,
        bodies,
        reused: files.len() - changed,
    })
}

fn reusable(old: &[File<'_>], files: &[File<'_>], access: &project::Access) -> Option<Vec<bool>> {
    if files.len() != old.len() {
        return None;
    }
    let mut dirty = vec![false; files.len()];
    for (id, (a, b)) in files.iter().zip(old).enumerate() {
        if a.name != b.name || a.index.get(32..64)? != b.index.get(32..64)? {
            return None;
        }
        dirty[id] = a.index[..32] != b.index[..32];
    }
    access.invalidate_importers(&mut dirty);
    Some(
        files
            .iter()
            .zip(old)
            .zip(dirty)
            .map(|((a, b), d)| !d && a.digest == b.digest)
            .collect(),
    )
}

/// A failed speculative check always takes the ordinary path, preserving
/// source order and original diagnostic positions.
pub fn check_incremental(
    root: &str,
    source: &str,
    packages: &[String],
    mut load: impl FnMut(usize, &str) -> std::result::Result<String, String>,
    prior: Option<&[u8]>,
) -> Result<CheckUpdate> {
    if let Some(hit) =
        prior.and_then(|data| previous(root, source, packages, &mut load, directory(root, data)?))
    {
        return Ok(hit);
    }
    let old = prior.and_then(|data| directory(root, data));
    let mut files = Vec::new();
    let (m, access) = project::collect_with(root, packages, &mut |id, name, at| {
        let imported;
        let text = if id == 0 {
            source
        } else {
            imported = load(id, name)
                .map_err(|msg| at.error("E080", format!("cannot import '{name}': {msg}")))?;
            &imported
        };
        let digest = hash(text.as_bytes());
        let found = old
            .as_ref()
            .and_then(|items| items.get(id))
            .filter(|f| f.digest == digest && f.name == name);
        let (module, index) = if let Some(f) = found {
            (
                parse::module(lex::tokens(text, id)?)?,
                Cow::Borrowed(f.index.as_ref()),
            )
        } else {
            let mut spans = Vec::new();
            let m = parse::parse(lex::tokens(text, id)?, None, Some(&mut spans))?;
            let index = Index::new(text, spans, &m).encode();
            (m, Cow::Owned(index))
        };
        files.push(File {
            name: Cow::Owned(name.to_owned()),
            digest,
            index,
        });
        Ok(module)
    })?;
    let skip = old
        .as_ref()
        .and_then(|prev| reusable(prev, &files, &access))
        .unwrap_or_default();
    let table = check::Symbols::collect(&m, access, crate::Target::Check)?;
    check::validate_selected(&m, &table, &skip)?;
    let checked = |at: crate::Pos| !skip.get(at.file).copied().unwrap_or(false);
    let bodies = m
        .functions
        .iter()
        .filter(|f| f.foreign.is_none() && checked(f.name.at))
        .count()
        + m.tests.iter().filter(|(n, _)| checked(n.at)).count();
    Ok(CheckUpdate::Checked {
        record: record(&files),
        checked: files.len(),
        bodies,
        reused: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compressed_index_round_trips_and_rejects_impossible_lengths() {
        let source = (0..150)
            .map(|n| format!("fn f{n:03}()->Int{{return 1}}\n"))
            .collect::<String>();
        let mut spans = vec![];
        let m = parse::parse(lex::tokens(&source, 0).unwrap(), None, Some(&mut spans)).unwrap();
        let index = Index::new(&source, spans, &m);
        let mut record = index.encode();
        let decoded = Index::decode(&record).unwrap();
        assert_eq!(decoded.spans, index.spans);
        assert_eq!(decoded.groups, index.groups);
        assert!(record.len() < 32 * 40);
        for n in 0..record.len() {
            assert!(Index::decode(&record[..n]).is_none());
        }
        let mut tail = &record[65..];
        assert_eq!(read_number(&mut tail), Some(source.len()));
        assert_eq!(read_number(&mut tail), Some(150));
        let first_run = record.len() - tail.len();
        for bad in [0, 65, 255] {
            record[first_run] = bad;
            assert!(Index::decode(&record).is_none());
        }
    }
}

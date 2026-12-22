//! One-shot checks store fingerprints and parser-confirmed boundaries.
//! A check server can also persist typed bodies in an explicit trusted cache.
use crate::{
    ast::{self, Module},
    check, is_identifier, lex,
    parse::{self, Span},
    project, Result,
};
use sha2::{Digest, Sha256};
use std::{borrow::Cow, collections::HashSet, ops::Range, sync::Arc};

mod dependencies;
mod parallel;
mod session;
mod typed;
use parallel::prepare;
pub use session::{CheckedProgram, CompilerSession};

const FORMAT: &[u8] = b"K9";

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

// Batch small length-prefixed fields. Large bodies bypass the scratch
// buffer, so the space bound depends on the grid width, not source bytes.
// Keep the exact byte stream used by previous cache records.
#[derive(Clone)]
struct Fields {
    hash: Sha256,
    pending: [u8; 512],
    used: usize,
}

impl Fields {
    fn new() -> Self {
        Self {
            hash: Sha256::new(),
            pending: [0; 512],
            used: 0,
        }
    }

    fn flush(&mut self) {
        if self.used != 0 {
            self.hash.update(&self.pending[..self.used]);
            self.used = 0;
        }
    }

    #[inline]
    fn field(&mut self, data: &[u8]) {
        let len = (data.len() as u64).to_le_bytes();
        if data.len() + 8 > self.pending.len() - self.used {
            self.flush();
            if data.len() + 8 > self.pending.len() {
                self.hash.update(len);
                self.hash.update(data);
                return;
            }
        }
        let start = self.used;
        self.used += 8 + data.len();
        self.pending[start..start + 8].copy_from_slice(&len);
        self.pending[start + 8..self.used].copy_from_slice(data);
    }
    fn byte(&mut self, byte: u8) {
        if self.used == self.pending.len() {
            self.flush();
        }
        self.pending[self.used] = byte;
        self.used += 1;
    }

    fn finish(mut self) -> Hash {
        self.flush();
        self.hash.finalize().into()
    }
}

fn take<'a>(input: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let result = input.get(..n)?;
    *input = &input[n..];
    Some(result)
}
// Unsigned LEB128 for offsets, lengths and back references. Reject
// overflows and overlong values even in an otherwise intact record.
fn number(bytes: &mut Vec<u8>, mut n: usize) {
    while n >= 128 {
        bytes.push(n as u8 | 128);
        n >>= 7;
    }
    bytes.push(n as u8);
}
fn read_number(input: &mut &[u8]) -> Option<usize> {
    let mut n = 0;
    for shift in (0..usize::BITS).step_by(7) {
        let byte = take(input, 1)?[0];
        let chunk = usize::from(byte & 127);
        if chunk > usize::MAX >> shift || (shift != 0 && byte == 0) {
            return None;
        }
        n |= chunk << shift;
        if byte < 128 {
            return Some(n);
        }
    }
    None
}

// The file digest identifies the changed modules. Within each module,
// number the bodies from zero. Share groups across nearby modules, but
// bound the work a single edit causes in its unchanged neighbours.
struct Grid {
    files: Range<usize>,
    groups: Range<usize>,
    direct: bool,
}

fn grids(files: &[File<'_>]) -> Vec<Grid> {
    let mut grids = Vec::new();
    let (mut start, mut offset) = (0, 0);
    while start < files.len() {
        let (mut end, mut largest, mut total) = (start, 0, 0);
        for f in &files[start..] {
            let n = f.index.spans.len();
            if end != start && total + n > 768 {
                break;
            }
            largest = largest.max(n);
            total += n;
            end += 1;
        }
        // A changed single-body file always checks its only body.
        let direct = largest <= 8;
        let count = if largest < 2 {
            0
        } else if direct {
            largest
        } else {
            // Each additional group pairs with every two earlier groups.
            // Accumulate C(k, 3) without multiplying three large factors.
            let (mut k, mut capacity) = (2usize, 0usize);
            while capacity < largest {
                capacity = capacity.saturating_add(k * (k - 1) / 2);
                k += 1;
            }
            k
        };
        grids.push(Grid {
            files: start..end,
            groups: offset..offset + count,
            direct,
        });
        start = end;
        offset += count;
    }
    grids
}

impl Grid {
    // Enumerate distinct triples a < b < c, increasing the largest
    // coordinate last. A single edit changes exactly three groups. No
    // other triple can be a subset of those groups. Multiple edits may
    // recheck extra bodies, but every changed body remains selected.
    fn next_triple() -> impl FnMut() -> [usize; 3] {
        let (mut a, mut b, mut c) = (0, 1, 2);
        move || {
            let triple = [a, b, c];
            a += 1;
            if a == b {
                a = 0;
                b += 1;
                if b == c {
                    b = 1;
                    c += 1;
                }
            }
            triple
        }
    }

    fn affected(&self, count: usize, prior: &[Hash], fresh: &[Hash]) -> impl Iterator<Item = bool> {
        let dirty: Vec<_> = prior.iter().zip(fresh).map(|(a, b)| a != b).collect();
        let direct = self.direct;
        let mut next = Self::next_triple();
        (0..count).map(move |i| {
            if count == 1 {
                true
            } else if direct {
                dirty[i]
            } else {
                let [a, b, c] = next();
                dirty[a] && dirty[b] && dirty[c]
            }
        })
    }

    fn fingerprints(&self, files: &[File<'_>], texts: &[Cow<'_, str>]) -> Option<Vec<Hash>> {
        let mut groups = vec![Fields::new(); self.groups.len()];
        let mut signatures = vec![None; self.groups.len()];
        for id in self.files.clone() {
            let spans = &files[id].index.spans;
            if spans.len() <= 1 {
                continue;
            }
            let mut next = Self::next_triple();
            for (i, span) in spans.iter().enumerate() {
                let declaration = texts[id].get(span.declaration..span.end)?.as_bytes();
                if self.direct {
                    groups[i].field(declaration);
                    continue;
                }
                // For scalar leaves the parser confirmed the name before
                // '(' and the namespace already covers names and visibility.
                // Remember the remaining signature separately in each group
                // so one edit cannot invalidate unrelated groups.
                let signature = if files[id].index.kind == SCALAR_LEAF {
                    Some(
                        texts[id]
                            .get(span.declaration..span.start)?
                            .split_once('(')?
                            .1,
                    )
                } else {
                    None
                };
                for group in next() {
                    let repeat = signature.is_some() && signature == signatures[group];
                    signatures[group] = signature;
                    groups[group].byte(u8::from(repeat));
                    groups[group].field(if repeat {
                        &declaration[span.start - span.declaration..]
                    } else {
                        declaration
                    });
                }
            }
        }
        Some(groups.into_iter().map(Fields::finish).collect())
    }
}

fn interface(text: &str, spans: &[Span]) -> Option<Hash> {
    let mut d = Fields::new();
    let mut prev = 0;
    for span in spans {
        d.field(text.get(prev..span.start)?.as_bytes());
        prev = span.end;
    }
    d.field(text.get(prev..)?.as_bytes());
    Some(d.finish())
}

// Imports, types, extern declarations, visibility and function names must
// stay identical before narrowing a signature change to reverse imports.
fn namespace(text: &str, spans: &[Span], module: &Module) -> Hash {
    let mut d = Fields::new();
    let mut prev = 0;
    for span in spans {
        d.field(&text.as_bytes()[prev..span.declaration]);
        prev = span.end;
    }
    d.field(&text.as_bytes()[prev..]);
    for f in &module.functions {
        d.byte(u8::from(f.exported));
        d.field(f.name.text.as_bytes());
    }
    d.finish()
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

#[derive(Clone, PartialEq)]
struct Index {
    kind: u8,
    interface: Hash,
    namespace: Hash,
    len: usize,
    spans: Vec<Span>,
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
            spans,
        }
    }
    fn encode(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(80 + self.spans.len() * 3);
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
        if !data.is_empty() {
            return None;
        }
        Some(Self {
            kind,
            interface,
            namespace,
            len,
            spans,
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

    fn align(&mut self, id: usize, text: &str) -> Option<()> {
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
        Some(())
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

#[derive(Clone)]
struct File<'a> {
    name: Cow<'a, str>,
    digest: Hash,
    index: Arc<Index>,
}
struct Record<'a> {
    files: Vec<File<'a>>,
    groups: Vec<Hash>,
}

// Equal declarations and layouts can share one immutable index even if
// the body text differs. Bound the search and copy only on a later edit.
const WINDOW: usize = 8;

// An alias can change "import a" from a sibling to a::lib even if
// every previously loaded source still exists with identical bytes.
fn aliases(packages: &[String]) -> Hash {
    let mut d = Fields::new();
    for name in packages {
        d.field(name.as_bytes());
    }
    d.finish()
}

fn header<'a>(packages: &[String], input: &'a [u8]) -> Option<&'a [u8]> {
    let mut input = input.strip_prefix(FORMAT)?;
    if read_number(&mut input)? != packages.len()
        || (!packages.is_empty() && take(&mut input, 32)? != aliases(packages))
    {
        return None;
    }
    Some(input)
}

fn record(files: &[File<'_>], groups: &[Hash], packages: &[String]) -> Vec<u8> {
    let mut data = Vec::with_capacity(files.len() * 128 + groups.len() * 32);
    data.extend_from_slice(FORMAT);
    number(&mut data, packages.len());
    if !packages.is_empty() {
        data.extend_from_slice(&aliases(packages));
    }
    number(&mut data, files.len());
    for f in files {
        number(&mut data, f.name.len());
        data.extend_from_slice(f.name.as_bytes());
        data.extend_from_slice(&f.digest);
    }
    for (i, f) in files.iter().enumerate() {
        if let Some(back) = files[..i]
            .iter()
            .rev()
            .take(WINDOW)
            .position(|p| p.index == f.index)
        {
            number(&mut data, 0);
            number(&mut data, back + 1);
            continue;
        }
        let index = f.index.encode();
        number(&mut data, index.len());
        data.extend_from_slice(&index);
    }
    for group in groups {
        data.extend_from_slice(group);
    }
    data
}
fn entry<'a>(input: &mut &'a [u8]) -> Option<(&'a str, Hash)> {
    let size = read_number(input)?;
    let name = std::str::from_utf8(take(input, size)?).ok()?;
    Some((name, take(input, 32)?.try_into().ok()?))
}
fn directory<'a>(root: &str, packages: &[String], input: &'a [u8]) -> Option<Record<'a>> {
    let mut input = header(packages, input)?;
    let count = read_number(&mut input)?;
    if count == 0 || count > input.len() / 33 {
        return None;
    }
    let mut entries = Vec::with_capacity(count.min(512));
    for id in 0..count {
        let (name, digest) = entry(&mut input)?;
        if (id == 0 && name != root) || (id != 0 && !name.split("::").all(is_identifier)) {
            return None;
        }
        entries.push((name, digest));
    }
    let mut files: Vec<File> = Vec::with_capacity(entries.len());
    for (name, digest) in entries {
        let size = read_number(&mut input)?;
        let index = if size == 0 {
            let back = read_number(&mut input)?;
            if !(1..=WINDOW).contains(&back) {
                return None;
            }
            files[files.len().checked_sub(back)?].index.clone()
        } else {
            Arc::new(Index::decode(take(&mut input, size)?)?)
        };
        files.push(File {
            name: Cow::Borrowed(name),
            digest,
            index,
        });
    }
    if input.len() != grids(&files).last()?.groups.end.checked_mul(32)? {
        return None;
    }
    let groups = input
        .chunks_exact(32)
        .map(|v| v.try_into().unwrap())
        .collect();
    Some(Record { files, groups })
}

/// Read the directory of a project without local package aliases.
pub fn check_unchanged(
    root: &str,
    source: &str,
    input: &[u8],
    load: impl FnMut(usize, &str) -> std::result::Result<String, String>,
) -> bool {
    check_package_unchanged(root, source, &[], input, load)
}

/// Check the alias list and every observed source without decoding indexes.
pub fn check_package_unchanged(
    root: &str,
    source: &str,
    packages: &[String],
    input: &[u8],
    mut load: impl FnMut(usize, &str) -> std::result::Result<String, String>,
) -> bool {
    let Some(mut input) = header(packages, input) else {
        return false;
    };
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
    let mut order = Vec::with_capacity(m.functions.len().min(256));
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

fn observe(id: usize, f: &mut File<'_>, text: &str, digest: Hash) -> Option<usize> {
    if digest == f.digest {
        return Some(0);
    }
    // An edit with identical spans can keep the shared index.
    if f.index.len != text.len() || interface(text, &f.index.spans) != Some(f.index.interface) {
        Arc::make_mut(&mut f.index).align(id, text)?;
    }
    f.digest = digest;
    Some(1)
}

fn previous(
    root: &str,
    source: &str,
    packages: &[String],
    load: &mut Loader<'_>,
    old: &Record<'_>,
) -> Option<CheckUpdate> {
    let mut files = old.files.clone();
    let mut texts = Vec::with_capacity(files.len());
    let mut edits = Vec::new();
    let mut changed = 0;
    let mut bodies = 0;
    // A previous scalar leaf has no descendants. Defer only those
    // comparisons so a changed import list still stops old path discovery.
    let mut leaves = Vec::new();
    let mut bytes = 0;
    for (id, f) in files.iter_mut().enumerate() {
        let text = if id == 0 {
            Cow::Borrowed(source)
        } else {
            Cow::Owned(load(id, &f.name).ok()?)
        };
        if f.index.kind == SCALAR_LEAF && text.len() >= 32 * 1024 {
            bytes += text.len();
            leaves.push((id, f, [0; 32]));
        } else {
            changed += observe(id, f, &text, hash(text.as_bytes()))?;
        }
        texts.push(text);
    }
    parallel::for_chunks(&mut leaves, bytes >= 1024 * 1024, |items| {
        for (id, _, digest) in items {
            *digest = hash(texts[*id].as_bytes());
        }
    });
    for (id, f, digest) in leaves {
        changed += observe(id, f, &texts[id], digest)?;
    }
    if changed == 0 {
        return Some(CheckUpdate::Reused);
    }
    let mut groups = old.groups.clone();
    for grid in grids(&files) {
        let changed_file = |&id: &usize| files[id].digest != old.files[id].digest;
        let mut selected = grid.files.clone().filter(changed_file).peekable();
        if selected.peek().is_none() {
            continue;
        }
        let fresh = grid.fingerprints(&files, &texts)?;
        let prior = &old.groups[grid.groups.clone()];
        groups[grid.groups.clone()].copy_from_slice(&fresh);
        for id in selected {
            let f = &files[id];
            let text = &texts[id];
            let mut pending = Vec::new();
            let before = bodies;
            let affected = grid.affected(f.index.spans.len(), prior, &fresh);
            for (i, changed) in affected.enumerate() {
                if changed {
                    let span = &f.index.spans[i];
                    let src = text.get(span.start..span.end)?;
                    let body = parse::isolated_body(lex::tokens(src, id).ok()?)?;
                    bodies += 1;
                    if standalone(text, *span, &body).is_none() {
                        pending.push((i, body));
                    }
                }
            }
            if bodies == before {
                return None;
            }
            if !pending.is_empty() {
                edits.push((id, pending));
            }
        }
    }
    if !edits.is_empty() {
        // In a graph with only scalar signatures, a leaf can contribute
        // only its function names. Keep the entire leaf for any spelling
        // used by an edited module, including aliases and callbacks.
        // Empty leaves still keep their import edges and discovery IDs.
        let mut words = HashSet::new();
        let scalar = files
            .iter()
            .all(|f| matches!(f.index.kind, SCALAR | SCALAR_LEAF));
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
            let index = &file.index;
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
        record: record(&files, &groups, packages),
        checked: changed,
        bodies,
        reused: files.len() - changed,
    })
}

// Map interleaved declarations to the merged function order followed by tests.
fn declaration_order(m: &Module, file_count: usize) -> Vec<Vec<(usize, usize, usize)>> {
    let mut order = vec![Vec::new(); file_count];
    for (i, f) in m.functions.iter().enumerate() {
        let at = f.name.at;
        if f.foreign.is_none() {
            order[at.file].push((at.line, at.column, i));
        }
    }
    for (i, (name, _)) in m.tests.iter().enumerate() {
        let at = name.at;
        order[at.file].push((at.line, at.column, m.functions.len() + i));
    }
    for items in &mut order {
        items.sort_unstable();
    }
    order
}

fn reusable(
    old: &Record<'_>,
    new: &Record<'_>,
    m: &Module,
    access: &project::Access,
) -> Option<Vec<bool>> {
    let files = &new.files;
    if files.len() != old.files.len() {
        return None;
    }
    let mut changed_files = Vec::with_capacity(files.len());
    for (a, b) in files.iter().zip(&old.files) {
        if a.name != b.name
            || a.index.namespace != b.index.namespace
            || a.index.spans.len() != b.index.spans.len()
        {
            return None;
        }
        changed_files.push(a.index.interface != b.index.interface);
    }
    let order = declaration_order(m, files.len());
    let mut skip = vec![true; m.functions.len() + m.tests.len()];
    let mut changed = vec![false; m.functions.len()];
    for grid in grids(files) {
        let before = &old.groups[grid.groups.clone()];
        let after = &new.groups[grid.groups.clone()];
        for id in grid.files.clone() {
            if old.files[id].digest == files[id].digest {
                continue;
            }
            let items = &order[id];
            for (&(_, _, body), affected) in
                items.iter().zip(grid.affected(items.len(), before, after))
            {
                if affected {
                    skip[body] = false;
                    if body < changed.len() && changed_files[id] {
                        changed[body] = true;
                    }
                }
            }
        }
    }
    if changed.iter().any(|c| *c) {
        access.invalidate_importers(&mut changed_files);
        let deps = dependencies::Dependencies {
            access,
            changed: &changed,
        };
        let bodies = m
            .functions
            .iter()
            .map(|f| (f.name.at, &f.body))
            .chain(m.tests.iter().map(|(name, block)| (name.at, block)));
        for (reusable, (at, block)) in skip.iter_mut().zip(bodies) {
            if *reusable && changed_files[at.file] && deps.block(block) {
                *reusable = false;
            }
        }
    }
    Some(skip)
}

struct Prepared<'s> {
    texts: Vec<Cow<'s, str>>,
    module: Module,
    access: project::Access,
    next: Record<'static>,
    skip: Vec<bool>,
}

/// A failed speculative check always takes the ordinary path, preserving
/// source order and original diagnostic positions. The record is bound
/// to the entry name and package alias list.
pub fn check_incremental(
    root: &str,
    source: &str,
    packages: &[String],
    mut load: impl FnMut(usize, &str) -> std::result::Result<String, String>,
    prior: Option<&[u8]>,
) -> Result<CheckUpdate> {
    let saved = prior.and_then(|data| directory(root, packages, data));
    if let Some(hit) = saved
        .as_ref()
        .and_then(|r| previous(root, source, packages, &mut load, r))
    {
        return Ok(hit);
    }
    let Prepared {
        module,
        access,
        next,
        skip,
        ..
    } = prepare(root, source, packages, &mut load, saved.as_ref())?;
    let table = check::Symbols::collect(&module, access, crate::Target::Check)?;
    check::validate_selected(&module, &table, &skip)?;
    let checked = |i| skip.get(i) != Some(&true);
    let bodies = module
        .functions
        .iter()
        .enumerate()
        .filter(|(i, f)| f.foreign.is_none() && checked(*i))
        .count()
        + (0..module.tests.len())
            .filter(|i| checked(module.functions.len() + i))
            .count();
    Ok(CheckUpdate::Checked {
        record: record(&next.files, &next.groups, packages),
        checked: next.files.len(),
        bodies,
        reused: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_groups_isolate_single_edits_to_signatures_and_bodies() {
        // 24 groups have 2,024 distinct triples. Include the boundaries
        // where adding one declaration needs another group.
        for (n, expected) in [
            (1, 0),
            (8, 8),
            (9, 5),
            (256, 13),
            (1936, 24),
            (2024, 24),
            (2025, 25),
        ] {
            let src: String = (0..n)
                .map(|i| format!("fn f{i}()->Int{{return 0}}\n"))
                .collect();
            let mut spans = Vec::new();
            let m = parse::parse(lex::tokens(&src, 0).unwrap(), None, Some(&mut spans)).unwrap();
            let files = [File {
                name: Cow::Borrowed("main"),
                digest: hash(src.as_bytes()),
                index: Arc::new(Index::new(&src, spans, &m)),
            }];
            let grid = grids(&files).pop().unwrap();
            assert_eq!(grid.groups.len(), expected);
            let run = |s: &str| grid.fingerprints(&files, &[Cow::Borrowed(s)]).unwrap();
            let prior = run(&src);
            for i in [0, n / 2, n - 1] {
                let span = files[0].index.spans[i];
                for offset in [span.start - 1, span.end - 2] {
                    let mut edited = src.clone();
                    edited.replace_range(offset..offset + 1, "1");
                    let fresh = run(&edited);
                    let affected: Vec<_> = grid
                        .affected(n, &prior, &fresh)
                        .enumerate()
                        .filter_map(|(j, hit)| hit.then_some(j))
                        .collect();
                    assert_eq!(affected, [i]);
                }
            }
            if n > 1 {
                let mut edited = src.clone();
                for i in [0, n - 1] {
                    let end = files[0].index.spans[i].end;
                    edited.replace_range(end - 2..end - 1, "2");
                }
                let fresh = run(&edited);
                let hits: Vec<_> = grid.affected(n, &prior, &fresh).collect();
                assert!(hits[0] && hits[n - 1]);
            }
        }
    }

    #[test]
    fn buffered_fields_preserve_cache_encoding_across_flushes() {
        let mut fields = Fields::new();
        let mut expected = Vec::new();
        for size in [504usize, 0, 503, 505, 513, 12, 5, 8192, 9] {
            let data = vec![size as u8; size];
            fields.field(&data);
            fields.byte(1);
            expected.extend_from_slice(&(size as u64).to_le_bytes());
            expected.extend_from_slice(&data);
            expected.push(1);
        }
        assert_eq!(fields.finish(), hash(&expected));
    }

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
        assert_eq!(decoded.interface, index.interface);
        assert_eq!(decoded.namespace, index.namespace);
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

    #[test]
    fn shared_indexes_reject_truncation_and_invalid_distances() {
        let source = "fn a()->Int{return 1}";
        let mut spans = Vec::new();
        let m = parse::parse(lex::tokens(source, 0).unwrap(), None, Some(&mut spans)).unwrap();
        let index = Arc::new(Index::new(source, spans, &m));
        let files = ["root", "sibling"].map(|name| File {
            name: Cow::Borrowed(name),
            digest: hash(source.as_bytes()),
            index: index.clone(),
        });
        let mut bytes = record(&files, &[], &[]);
        let decoded = directory("root", &[], &bytes).unwrap();
        assert!(Arc::ptr_eq(
            &decoded.files[0].index,
            &decoded.files[1].index
        ));
        for end in 0..bytes.len() {
            assert!(directory("root", &[], &bytes[..end]).is_none());
        }
        for back in [0, 2, 9, 255] {
            *bytes.last_mut().unwrap() = back;
            assert!(directory("root", &[], &bytes).is_none());
        }
    }
}

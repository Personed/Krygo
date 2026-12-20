//! Revalidate the complete file graph on each invocation. A body edit
//! cannot change a signature, generic constraint, effect or visibility.
//! Keep the resolved table and digests, never function implementations.
use crate::{
    ast::{self, Module},
    check,
    ir::Signature,
    is_identifier, lex, parse, project, Result,
};
use bincode::Options;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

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

#[derive(Serialize, Deserialize)]
struct File {
    name: String,
    #[serde(with = "digest_bytes")]
    digest: Hash,
    interface: Hash,
    len: usize,
    bodies: Vec<Body>,
}
#[derive(Serialize, Deserialize)]
struct Body {
    start: usize,
    end: usize,
    #[serde(with = "digest_bytes")]
    digest: Hash,
    // Index in the merged, postorder signature table. Tests have no signature.
    function: Option<usize>,
}
fn hash(bytes: &[u8]) -> Hash {
    Sha256::digest(bytes).into()
}
fn codec() -> impl Options {
    bincode::DefaultOptions::new().with_limit(64 * 1024 * 1024)
}

fn interface(text: &str, bodies: &[Body]) -> Option<Hash> {
    let mut digest = Sha256::new();
    let mut prev = 0;
    for b in bodies {
        let chunk = text.get(prev..b.start)?;
        digest.update((chunk.len() as u64).to_le_bytes());
        digest.update(chunk.as_bytes());
        prev = b.end;
    }
    digest.update(text.get(prev..)?.as_bytes());
    Some(digest.finalize().into())
}
fn analyze(id: usize, name: &str, text: &str) -> Result<(Module, File)> {
    let mut spans = vec![];
    let module = parse::parse(lex::tokens(text, id)?, None, Some(&mut spans))?;
    let bodies = spans
        .into_iter()
        .map(|(start, end)| Body {
            start,
            end,
            digest: hash(&text.as_bytes()[start..end]),
            function: None,
        })
        .collect::<Vec<_>>();
    let file = File {
        name: name.to_owned(),
        digest: hash(text.as_bytes()),
        len: text.len(),
        interface: interface(text, &bodies).unwrap(),
        bodies,
    };
    Ok((module, file))
}

// Try the previous boundaries, allowing one insertion or deletion. If
// several edits shifted offsets, let the regular parser rediscover spans.
fn changes(
    id: usize,
    file: &mut File,
    text: &str,
) -> Option<Vec<(Option<usize>, crate::ast::Block)>> {
    let mut edits = vec![];
    let diff = isize::try_from(text.len())
        .ok()?
        .checked_sub(isize::try_from(file.len).ok()?)?;
    let mut delta = 0isize;
    let mut adjusted = Vec::with_capacity(file.bodies.len());
    for b in &file.bodies {
        let start = b.start.checked_add_signed(delta)?;
        let mut end = b.end.checked_add_signed(delta)?;
        let mut digest = b.digest;
        if text.as_bytes().get(start..end).map(hash) != Some(digest) {
            delta = diff;
            end = b.end.checked_add_signed(delta)?;
            digest = hash(text.get(start..end)?.as_bytes());
            let block = parse::isolated_body(lex::tokens(text.get(start..end)?, id).ok()?)?;
            edits.push((b.function, block));
        }
        adjusted.push(Body {
            start,
            end,
            function: b.function,
            digest,
        });
    }
    if interface(text, &adjusted)? != file.interface {
        return None;
    }
    file.bodies = adjusted;
    Some(edits)
}

// Keep a tiny directory in front of the body index, so an unchanged graph
// needs neither body metadata nor the symbol table deserialized.
fn encode(files: &[File]) -> Option<Vec<u8>> {
    let header: Vec<_> = files.iter().map(|f| (&f.name, f.digest)).collect();
    let mut bytes = codec().serialize(&header).ok()?;
    bytes.reserve(files.iter().map(|f| f.bodies.len() * 46 + 96).sum());
    codec().serialize_into(&mut bytes, files).ok()?;
    Some(bytes)
}
type Loader<'a> = dyn FnMut(usize, &str) -> std::result::Result<String, String> + 'a;

// The signature directory allows a function that refers only to its
// parameters and literals to skip decoding every other declaration.
// Calls, constructors, fields and patterns require the complete table.
fn independent(block: &ast::Block, sig: &Signature) -> bool {
    fn local(e: &ast::Expr, sig: &Signature) -> bool {
        use ast::Kind::*;
        match &e.kind {
            Bool(_) | Int(_) | Float(_) => true,
            Text(t) => !t.contains('{'),
            Var(n) => sig.params.iter().any(|(name, _)| name == &n.text),
            Unary(_, a) => local(a, sig),
            Binary(a, _, b) => local(a, sig) && local(b, sig),
            _ => false,
        }
    }
    block.iter().all(|stmt| match stmt {
        ast::Stmt::Return(_, e) | ast::Stmt::Do(e) => local(e, sig),
        ast::Stmt::If(e, a, b) => local(e, sig) && independent(a, sig) && independent(b, sig),
        ast::Stmt::While(e, a) => local(e, sig) && independent(a, sig),
        _ => false,
    })
}

fn names(table: &check::Symbols) -> Hash {
    let mut state = Sha256::new();
    for f in &table.functions {
        state.update(f.name.as_bytes());
        state.update([0]);
    }
    state.finalize().into()
}
fn write_symbols(record: &mut Vec<u8>, symbols: &check::Symbols) -> Option<()> {
    record.extend(names(symbols));
    let mut encoded = Vec::with_capacity(symbols.functions.len() * 32);
    let mut offsets = Vec::with_capacity(symbols.functions.len());
    for sig in &symbols.functions {
        offsets.push(encoded.len());
        codec().serialize_into(&mut encoded, sig).ok()?;
    }
    codec().serialize_into(&mut *record, &offsets).ok()?;
    record.extend(encoded);
    codec()
        .serialize_into(record, &(&symbols.data, &symbols.access))
        .ok()
}
struct Table<'a> {
    offsets: Vec<usize>,
    bytes: &'a [u8],
}
impl<'a> Table<'a> {
    fn open(input: &'a [u8]) -> Option<Self> {
        let mut input = input.get(32..)?;
        Some(Self {
            offsets: codec().deserialize_from(&mut input).ok()?,
            bytes: input,
        })
    }
    fn signature(&self, i: usize) -> Option<Signature> {
        let mut bytes = self.bytes.get(*self.offsets.get(i)?..)?;
        codec().deserialize_from(&mut bytes).ok()
    }
    fn all(&self) -> Option<check::Symbols> {
        let mut bytes = self.bytes;
        let mut functions = Vec::with_capacity(self.offsets.len());
        for _ in &self.offsets {
            functions.push(codec().deserialize_from(&mut bytes).ok()?);
        }
        let (data, access) = codec().deserialize(bytes).ok()?;
        Some(check::Symbols {
            functions,
            data,
            access,
        })
    }
}

// A matching namespace and data layout permits selective invalidation on
// signature edits. New names, types or import topology take the full path.
fn reusable(mut input: &[u8], files: &[File], current: &check::Symbols) -> Option<Vec<bool>> {
    let _: Vec<(String, Hash)> = codec().deserialize_from(&mut input).ok()?;
    let old: Vec<File> = codec().deserialize_from(&mut input).ok()?;
    if files.len() != old.len() || files.iter().zip(&old).any(|(a, b)| a.name != b.name) {
        return None;
    }
    if input.get(..32)? != names(current) {
        return None;
    }
    // The last signature ends immediately before the layout. A signature
    // edit only needs that layout, not all the other decoded signatures.
    let table = Table::open(input)?;
    let mut tail = table.bytes;
    if let Some(&offset) = table.offsets.last() {
        tail = tail.get(offset..)?;
        let _: Signature = codec().deserialize_from(&mut tail).ok()?;
    }
    let (data, access): (Vec<crate::ir::Data>, project::Access) = codec().deserialize(tail).ok()?;
    if access != current.access || data != current.data {
        return None;
    }
    let mut dirty = files
        .iter()
        .zip(&old)
        .map(|(a, b)| a.interface != b.interface)
        .collect::<Vec<_>>();
    current.access.invalidate_importers(&mut dirty);
    Some(
        files
            .iter()
            .zip(old)
            .zip(dirty)
            .map(|((a, b), affected)| !affected && a.digest == b.digest)
            .collect(),
    )
}

/// A validated prefix is enough to prove that every source is identical.
/// A truncated directory falls through to the full record.
pub fn check_unchanged(
    root: &str,
    source: &str,
    input: &[u8],
    mut load: impl FnMut(usize, &str) -> std::result::Result<String, String>,
) -> bool {
    let Ok(header) = codec().deserialize_from::<_, Vec<(String, Hash)>>(input) else {
        return false;
    };
    if !header
        .first()
        .is_some_and(|(name, digest)| name == root && *digest == hash(source.as_bytes()))
    {
        return false;
    }
    header
        .into_iter()
        .enumerate()
        .skip(1)
        .all(|(id, (name, digest))| {
            name.split("::").all(is_identifier)
                && load(id, &name).is_ok_and(|s| hash(s.as_bytes()) == digest)
        })
}

fn previous(
    root: &str,
    source: &str,
    load: &mut Loader<'_>,
    mut input: &[u8],
) -> Option<CheckUpdate> {
    let header: Vec<(String, Hash)> = codec().deserialize_from(&mut input).ok()?;
    if header.first()?.0 != root {
        return None;
    }
    let mut updates = vec![];
    for (id, (name, old)) in header.iter().enumerate() {
        let text = if id == 0 {
            std::borrow::Cow::Borrowed(source)
        } else {
            if !name.split("::").all(is_identifier) {
                return None;
            }
            std::borrow::Cow::Owned(load(id, name).ok()?)
        };
        let digest = hash(text.as_bytes());
        if *old != digest {
            updates.push((id, text, digest))
        }
    }
    let changed = updates.len();
    if changed == 0 {
        return Some(CheckUpdate::Reused);
    }
    let mut files: Vec<File> = codec().deserialize_from(&mut input).ok()?;
    let mut edits = vec![];
    for (id, text, digest) in updates {
        let file = files.get_mut(id)?;
        let text = text.as_ref();
        if let Some(blocks) = changes(id, file, text) {
            for (index, b) in blocks {
                edits.push((id, index, b));
            }
        } else {
            let (m, mut fresh) = analyze(id, &file.name, text).ok()?;
            if file.interface != fresh.interface || file.bodies.len() != fresh.bodies.len() {
                return None;
            }
            let mut functions = m
                .functions
                .into_iter()
                .filter(|f| f.foreign.is_none())
                .map(|f| f.body);
            let mut tests = m.tests.into_iter().map(|(_, body)| body);
            for (old, new) in file.bodies.iter().zip(&mut fresh.bodies) {
                new.function = old.function;
                let block = if old.function.is_some() {
                    functions.next()?
                } else {
                    tests.next()?
                };
                if old.digest != new.digest {
                    edits.push((id, old.function, block));
                }
            }
            *file = fresh;
        }
        file.digest = digest;
        file.len = text.len();
    }
    let table = Table::open(input)?;
    let mut complete = None;
    // Failed speculative checks are always repeated by the ordinary
    // checker to obtain exact global ordering and original coordinates.
    for (file, index, body) in &edits {
        if let Some(i) = index {
            let sig = table.signature(*i)?;
            if independent(body, &sig) {
                let local = check::Symbols {
                    functions: vec![sig],
                    data: vec![],
                    access: project::Access::default(),
                };
                check::check_body(&local, Some(0), crate::Pos::default(), body).ok()?;
                continue;
            }
        }
        if complete.is_none() {
            complete = Some(table.all()?)
        }
        check::check_body(
            complete.as_ref()?,
            *index,
            crate::Pos {
                file: *file,
                line: 1,
                column: 1,
            },
            body,
        )
        .ok()?;
    }
    let mut record = encode(&files)?;
    record.extend_from_slice(input);
    Some(CheckUpdate::Checked {
        record,
        checked: changed,
        bodies: edits.len(),
        reused: files.len() - changed,
    })
}

pub fn check_incremental(
    root: &str,
    source: &str,
    packages: &[String],
    mut load: impl FnMut(usize, &str) -> std::result::Result<String, String>,
    prior: Option<&[u8]>,
) -> Result<CheckUpdate> {
    if let Some(hit) = prior.and_then(|p| previous(root, source, &mut load, p)) {
        return Ok(hit);
    }
    let mut files = vec![];
    let (m, access) = project::collect_with(root, packages, &mut |id, name, at| {
        let imported;
        let text = if id == 0 {
            source
        } else {
            imported = load(id, name)
                .map_err(|msg| at.error("E080", format!("cannot import '{name}': {msg}")))?;
            &imported
        };
        let (module, file) = analyze(id, name, text)?;
        files.push(file);
        Ok(module)
    })?;
    let symbols = check::Symbols::collect(&m, access, crate::Target::Check)?;
    let skip = prior
        .and_then(|bytes| reusable(bytes, &files, &symbols))
        .unwrap_or_else(|| vec![false; files.len()]);
    check::validate_selected(&m, &symbols, &skip)?;
    let mut order = vec![vec![]; files.len()];
    for (index, f) in m
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| f.foreign.is_none())
    {
        let at = f.name.at;
        order[at.file].push((at.line, at.column, Some(index)));
    }
    for (test, _) in &m.tests {
        let at = test.at;
        order[at.file].push((at.line, at.column, None));
    }
    for (file, mut entries) in files.iter_mut().zip(order) {
        entries.sort_unstable();
        for (body, (_, _, index)) in file.bodies.iter_mut().zip(entries) {
            body.function = index
        }
    }
    let mut record = encode(&files).unwrap_or_default();
    if record.is_empty() || write_symbols(&mut record, &symbols).is_none() {
        record.clear();
    }
    Ok(CheckUpdate::Checked {
        record,
        checked: files.len(),
        bodies: files
            .iter()
            .zip(skip)
            .filter(|(_, omit)| !*omit)
            .map(|(f, _)| f.bodies.len())
            .sum(),
        reused: 0,
    })
}

mod digest_bytes {
    use serde::{Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &super::Hash, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bytes(v)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<super::Hash, D::Error> {
        struct Bytes;
        impl serde::de::Visitor<'_> for Bytes {
            type Value = super::Hash;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("32 digest bytes")
            }
            fn visit_bytes<E: serde::de::Error>(self, bytes: &[u8]) -> Result<Self::Value, E> {
                bytes
                    .try_into()
                    .map_err(|_| E::invalid_length(bytes.len(), &self))
            }
        }
        d.deserialize_bytes(Bytes)
    }
}

//! Typed snapshot with optional persistence. Each request resolves imports anew.
use super::*;
use crate::{backend, ir, Backend, Binary, CodeCache, Target};

struct Snapshot {
    packages: Vec<String>,
    record: Record<'static>,
    program: ir::Program,
    table: check::Symbols,
    texts: Vec<Cow<'static, str>>,
    order: Vec<Vec<(usize, usize, usize)>>,
    dirty: Vec<bool>,
}

struct Patch {
    file: usize,
    span: usize,
    end: usize,
    body: ir::Block,
}

impl Snapshot {
    // A single edit inside a known block leaves all signatures and names
    // untouched. Verify the complete prefix and suffix, including comments,
    // and keep the fast path only if every following source position is stable.
    fn patch(&self, file: usize, text: &str) -> Option<Patch> {
        let old = &self.texts[file];
        let chunk = old
            .as_bytes()
            .chunks(64)
            .zip(text.as_bytes().chunks(64))
            .position(|(a, b)| a != b)?
            * 64;
        let first = chunk
            + old.as_bytes()[chunk..]
                .iter()
                .zip(&text.as_bytes()[chunk..])
                .position(|(a, b)| a != b)?;
        let spans = &self.record.files[file].index.spans;
        let i = spans.partition_point(|s| s.end <= first);
        let span = spans.get(i)?;
        if first <= span.start {
            return None;
        }
        let end = text.len().checked_sub(old.len() - span.end)?;
        let tail = text.get(end..)?;
        if tail != &old[span.end..] {
            return None;
        }
        let block = text.get(span.start..end)?;
        let original = &old[span.start..span.end];
        let lines = |s: &str| s.as_bytes().iter().filter(|b| **b == b'\n').count();
        let width = |s: &str| s.rsplit('\n').next().unwrap().chars().count();
        if lines(block) != lines(original)
            || (!tail.is_empty()
                && !tail.starts_with('\n')
                && !tail.starts_with("\r\n")
                && width(block) != width(original))
        {
            return None;
        }
        let mut tokens = lex::tokens(block, file).ok()?;
        let prefix = &text[..span.start];
        let (line, column) = (lines(prefix), width(prefix));
        for token in &mut tokens {
            if token.at.line == 1 {
                token.at.column += column;
            }
            token.at.line += line;
        }
        let body = parse::isolated_body(tokens)?;
        let (line, column, id) = self.order[file][i];
        let at = crate::Pos { file, line, column };
        let function = (id < self.program.functions.len()).then_some(id);
        let body = check::typed_body(&self.table, function, at, &body).ok()?;
        Some(Patch {
            file,
            span: i,
            end,
            body,
        })
    }

    fn apply(&mut self, patch: Patch, text: &str) {
        let Patch {
            file,
            span,
            end,
            body,
        } = patch;
        let id = self.order[file][span].2;
        let functions = self.program.functions.len();
        if id < functions {
            self.program.functions[id].body = body;
        } else {
            self.program.tests[id - functions].1 = body;
        }
        let index = &mut self.record.files[file].index;
        let prev = index.spans[span];
        self.texts[file]
            .to_mut()
            .replace_range(prev.start..prev.end, &text[prev.start..end]);
        if prev.end != end {
            let index = Arc::make_mut(index);
            index.len = text.len();
            index.spans[span].end = end;
            for s in &mut index.spans[span + 1..] {
                s.declaration = s.declaration - prev.end + end;
                s.start = s.start - prev.end + end;
                s.end = s.end - prev.end + end;
            }
        }
        self.dirty[file] = true;
    }

    // Exact text comparisons suffice on the fast path. Rebuild only the
    // affected fingerprint grids before a subsequent structural edit.
    fn refresh(&mut self) {
        for (file, dirty) in self.dirty.iter().enumerate() {
            if *dirty {
                self.record.files[file].digest = hash(self.texts[file].as_bytes());
            }
        }
        for grid in grids(&self.record.files) {
            if self.dirty[grid.files.clone()].contains(&true) {
                let groups = grid
                    .fingerprints(&self.record.files, &self.texts)
                    .expect("validated spans");
                self.record.groups[grid.groups].copy_from_slice(&groups);
            }
        }
        self.dirty.fill(false);
    }

    fn quick(
        &mut self,
        source: &str,
        mut load: impl FnMut(&str, &mut Vec<u8>) -> std::result::Result<(), String>,
        scratch: &mut Vec<u8>,
        prefix: &mut Vec<std::result::Result<Option<String>, String>>,
    ) -> Option<usize> {
        let mut patches = Vec::new();
        if self.texts[0] != source {
            patches.push(self.patch(0, source)?)
        }
        for (id, file) in self.record.files.iter().enumerate().skip(1) {
            // Compare bytes first. Matching a checked UTF-8 string proves
            // validity and lets us reuse the same read buffer for the next file.
            scratch.clear();
            prefix.push(load(&file.name, scratch).and_then(|()| {
                if scratch.as_slice() == self.texts[id].as_bytes() {
                    Ok(None)
                } else {
                    String::from_utf8(std::mem::take(scratch))
                        .map(Some)
                        .map_err(|e| e.to_string())
                }
            }));
            if let Some(text) = prefix.last()?.as_ref().ok()? {
                patches.push(self.patch(id, text)?);
            }
        }
        // Apply only once every edited module has passed validation.
        let count = patches.len();
        for patch in patches {
            let text = if patch.file == 0 {
                source
            } else {
                prefix[patch.file - 1].as_ref().ok()?.as_deref()?
            };
            self.apply(patch, text);
        }
        Some(count)
    }
}

/// Owns the last successful type-checked project and its dependency metadata.
/// Drop the session to release its memory. Failed checks keep the old snapshot.
#[derive(Default)]
pub struct CompilerSession {
    last: Option<Snapshot>,
    scratch: Vec<u8>,
}

/// A successful check borrows the session until the caller finishes emitting.
/// No program from an earlier request is accessible after a failed check.
pub struct CheckedProgram<'a> {
    program: &'a ir::Program,
    /// All of the previously observed inputs matched.
    pub reused: bool,
    /// Number of function and test bodies checked in this request.
    pub bodies: usize,
}

impl CheckedProgram<'_> {
    /// Emit library exports from the validated IR, as in build --target wasm.
    pub fn binary(&self, backend: Backend, cache: &mut dyn CodeCache) -> Result<Binary> {
        backend::compile(self.program, Target::Check, backend, cache)
    }
}

impl CompilerSession {
    /// Check the entry text and the current contents of its resolved imports.
    /// The loader has the same contract as in compile_package.
    pub fn check(
        &mut self,
        root: &str,
        source: &str,
        packages: &[String],
        mut load: impl FnMut(&str) -> std::result::Result<String, String>,
    ) -> Result<CheckedProgram<'_>> {
        self.check_cached(
            root,
            source,
            packages,
            |name, buf| {
                *buf = load(name)?.into_bytes();
                Ok(())
            },
            &mut (),
        )
    }

    /// Save only the last successful graph, typically when closing stdin.
    pub fn persist(&mut self, cache: &mut dyn CodeCache) {
        if !cache.enabled() {
            return;
        }
        if let Some(snapshot) = &mut self.last {
            snapshot.refresh();
            let key = typed::key(&snapshot.record.files[0].name, &snapshot.packages);
            if let Some(bytes) =
                typed::save(&snapshot.record, &snapshot.packages, &snapshot.program)
            {
                cache.write(&key, &bytes)
            }
        }
    }

    /// Use a trusted compiler-specific cache on first request only.
    /// The loader appends the file bytes to the empty supplied buffer.
    pub fn check_cached(
        &mut self,
        root: &str,
        source: &str,
        packages: &[String],
        mut load: impl FnMut(&str, &mut Vec<u8>) -> std::result::Result<(), String>,
        cache: &mut dyn CodeCache,
    ) -> Result<CheckedProgram<'_>> {
        let mut old = self.last.as_mut().filter(|snapshot| {
            snapshot.packages == packages && snapshot.record.files[0].name == root
        });
        // Pass the observed prefix into discovery, including failed
        // resolutions. Each module is read at most once per request.
        let mut prefix = Vec::new();
        let fast = old
            .as_mut()
            .and_then(|s| s.quick(source, &mut load, &mut self.scratch, &mut prefix));
        let bodies = if let Some(count) = fast {
            count
        } else {
            let bytes = if old.is_none() && cache.enabled() {
                cache.read(&typed::key(root, packages))
            } else {
                None
            };
            let mut restored = bytes
                .as_deref()
                .and_then(|b| typed::load(root, packages, b));
            let texts = old.as_ref().map(|s| &s.texts);
            let mut seen = prefix
                .into_iter()
                .enumerate()
                .map(|(i, entry)| {
                    entry.map(|s| s.unwrap_or_else(|| texts.unwrap()[i + 1].to_string()))
                })
                .collect::<Vec<_>>()
                .into_iter();
            let prior = old
                .map(|snapshot| {
                    snapshot.refresh();
                    &snapshot.record
                })
                .or_else(|| restored.as_ref().map(|p| &p.0));
            let Prepared {
                module,
                access,
                next,
                skip,
                texts,
            } = prepare(
                root,
                source,
                packages,
                &mut |_, name| {
                    seen.next().unwrap_or_else(|| {
                        let mut buf = Vec::new();
                        load(name, &mut buf)?;
                        String::from_utf8(buf).map_err(|e| e.to_string())
                    })
                },
                prior,
            )?;
            let mut table = check::Symbols::collect(&module, access, Target::Check)?;
            let (program, count) = check::validate_cached(
                &module,
                &mut table,
                restored
                    .as_mut()
                    .map(|p| &mut p.1)
                    .or_else(|| self.last.as_mut().map(|s| &mut s.program)),
                &skip,
                true,
            )?;
            self.last = Some(Snapshot {
                order: declaration_order(&module, texts.len()),
                dirty: vec![false; texts.len()],
                texts: texts
                    .into_iter()
                    .map(|s| Cow::Owned(s.into_owned()))
                    .collect(),
                program,
                table,
                record: next,
                packages: packages.to_owned(),
            });
            count
        };
        Ok(CheckedProgram {
            program: &self.last.as_ref().expect("successful check").program,
            reused: fast == Some(0),
            bodies,
        })
    }
}

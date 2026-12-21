//! A process-local typed snapshot. No code or IR is deserialized from a
//! directory supplied by a client. Each request reopens all logical imports.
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
        let first = old.bytes().zip(text.bytes()).position(|(a, b)| a != b)?;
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
        mut load: impl FnMut(&str) -> std::result::Result<String, String>,
        prefix: &mut Vec<std::result::Result<String, String>>,
    ) -> Option<usize> {
        let mut patch = if self.texts[0] == source {
            None
        } else {
            Some(self.patch(0, source)?)
        };
        for (id, file) in self.record.files.iter().enumerate().skip(1) {
            prefix.push(load(&file.name));
            let text = prefix.last()?.as_ref().ok()?;
            if *text != self.texts[id] {
                if patch.is_some() {
                    return None;
                }
                patch = Some(self.patch(id, text)?);
            }
        }
        if let Some(patch) = patch {
            let text = if patch.file == 0 {
                source
            } else {
                prefix[patch.file - 1].as_ref().ok()?
            };
            self.apply(patch, text);
            Some(1)
        } else {
            Some(0)
        }
    }
}

/// Owns the last successful type-checked project and its dependency metadata.
/// Drop the session to release its memory. Failed checks keep the old snapshot.
#[derive(Default)]
pub struct CompilerSession {
    last: Option<Snapshot>,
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
        let mut old = self.last.as_mut().filter(|snapshot| {
            snapshot.packages == packages && snapshot.record.files[0].name == root
        });
        // Pass the observed prefix into discovery, including failed
        // resolutions. Each module is read at most once per request.
        let mut prefix = Vec::new();
        let fast = old
            .as_mut()
            .and_then(|s| s.quick(source, &mut load, &mut prefix));
        let bodies = if let Some(count) = fast {
            count
        } else {
            let prior = old.map(|snapshot| {
                snapshot.refresh();
                &snapshot.record
            });
            let mut prefix = prefix.into_iter();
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
                &mut |_, name| prefix.next().unwrap_or_else(|| load(name)),
                prior,
            )?;
            let mut table = check::Symbols::collect(&module, access, Target::Check)?;
            let (program, count) = check::validate_cached(
                &module,
                &mut table,
                self.last.as_mut().map(|s| &mut s.program),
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

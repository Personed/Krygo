use super::*;

// Import resolution stays on the calling thread. A module without the
// literal keyword cannot introduce another file, so its lexer and parser
// can wait for a worker without changing any discovery ID. A false positive
// (e.g. "import" in a comment) just takes the synchronous path.
struct Pending<'s> {
    name: String,
    text: Cow<'s, str>,
    parsed: Option<Result<(Module, Hash, Arc<Index>)>>,
}
impl Pending<'_> {
    fn parse(&self, id: usize, old: Option<&Record<'_>>) -> Result<(Module, Hash, Arc<Index>)> {
        let digest = hash(self.text.as_bytes());
        let tokens = lex::tokens(&self.text, id)?;
        if let Some(found) = old
            .and_then(|r| r.files.get(id))
            .filter(|f| f.digest == digest && f.name == self.name)
        {
            return Ok((parse::module(tokens)?, digest, found.index.clone()));
        }
        let mut spans = Vec::new();
        let m = parse::parse(tokens, None, Some(&mut spans))?;
        let index = Index::new(&self.text, spans, &m);
        Ok((m, digest, Arc::new(index)))
    }
}

fn parse_leaves(pending: &mut [Pending<'_>], old: Option<&Record<'_>>) {
    let mut leaves: Vec<_> = pending
        .iter_mut()
        .enumerate()
        .filter(|(_, p)| p.parsed.is_none())
        .collect();
    let bytes = leaves.iter().map(|(_, p)| p.text.len()).sum::<usize>();
    let parse = |work: &mut [(usize, &mut Pending)]| {
        for (id, p) in work {
            p.parsed = Some(p.parse(*id, old));
        }
    };
    for_chunks(&mut leaves, bytes >= 96 * 1024, parse);
}

pub(super) fn for_chunks<T: Send>(
    items: &mut [T],
    parallel: bool,
    visit: impl Fn(&mut [T]) + Sync,
) {
    if !parallel || items.len() < 2 {
        return visit(items);
    }
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(4);
    std::thread::scope(|scope| {
        let chunk = items.len().div_ceil(threads);
        let mut groups = items.chunks_mut(chunk);
        let first = groups.next().unwrap();
        for group in groups {
            scope.spawn(|| visit(group));
        }
        visit(first);
    });
}

pub(super) fn prepare<'s>(
    root: &str,
    source: &'s str,
    packages: &[String],
    load: &mut Loader<'_>,
    old: Option<&Record<'_>>,
) -> Result<Prepared<'s>> {
    let mut pending = Vec::new();
    // Use the ordinary resolver for both passes. Only import edges matter
    // for scheduling. Replay in DFS order to report the first lexer,
    // declaration or import error even when workers finish out of order.
    let discovery = project::collect_with(root, packages, &mut |id, key, at| {
        let text = if id == 0 {
            Cow::Borrowed(source)
        } else {
            Cow::Owned(
                load(id, key)
                    .map_err(|msg| at.error("E080", format!("cannot import '{key}': {msg}")))?,
            )
        };
        let mut item = Pending {
            name: key.to_owned(),
            text,
            parsed: None,
        };
        let mut edges = Module::default();
        if id == 0 || item.text.len() < 4096 || item.text.contains("import") {
            let (m, digest, index) = item.parse(id, old)?;
            edges
                .imports
                .extend(m.imports.iter().map(|import| crate::ast::Import {
                    path: import.path.clone(),
                    alias: import.alias.clone(),
                }));
            item.parsed = Some(Ok((m, digest, index)));
        }
        pending.push(item);
        Ok(edges)
    });
    parse_leaves(&mut pending, old);
    let mut files = Vec::with_capacity(pending.len());
    let mut error = discovery.err();
    let (m, access) = project::collect_with(root, packages, &mut |id, name, _| {
        let Some(item) = pending.get_mut(id) else {
            return Err(error.take().expect("failed to load discovered module"));
        };
        debug_assert_eq!(item.name, name);
        let (m, digest, index) = item.parsed.take().expect("completed module parser")?;
        files.push(File {
            name: Cow::Owned(std::mem::take(&mut item.name)),
            digest,
            index,
        });
        Ok(m)
    })?;
    let texts: Vec<_> = pending.into_iter().map(|p| p.text).collect();
    let mut groups = Vec::new();
    for grid in grids(&files) {
        groups.extend(
            grid.fingerprints(&files, &texts)
                .expect("parser-confirmed body spans"),
        );
    }
    let next = Record { files, groups };
    let skip = old
        .and_then(|prev| reusable(prev, &next, &m, &access))
        .unwrap_or_default();
    Ok(Prepared {
        texts,
        module: m,
        access,
        next,
        skip,
    })
}

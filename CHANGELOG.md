# Changelog

## 0.2.0 · December 19, 2026

### Language

- `List<T>`, `Array<T, N>` and `Map<K, V>` with value semantics, collection loops and checked indexing.
- Generic records, functions and enum payloads. The `Key` constraint limits map keys to types with deterministic ordering.
- Exhaustive `match` on enums and booleans, built-in `Option<T>` and `Result<T, E>`, and propagation with `?`.
- Sibling imports with explicit `pub` exports. `krygo test` runs tests across a project, loading shared dependencies once.
- New collection operations plus `split`, `trim` and `parse_int`. See the [language guide](docs/language.md).

### Compiler

The front end now produces a [typed IR](src/ir.rs). Check mode returns after semantic validation. Only application and test builds run the Rust emitter. The backend avoids copying a collection for simple reads and can reuse storage when the same variable is rebound to a collection update.

### Example

The [Vértice program](examples/vertice/README.md) implements three racing championships in Krygo. The example includes an input file, pure tests, a resumable command journal and a record/replay regression test.

### Migration

- `enum`, `match`, `import` and `pub` are reserved. New built-ins and type names may require renaming user declarations.
- The CLI still defaults to `main.kg`. New project imports use sibling files with globally unique declarations.
- Rust API users constructing `Pos` literals must initialize `file` to zero for the root. `compile` keeps its single-source API. `compile_project` takes a loader for additional modules.
- The trace format remains version 1. Only the console and clock are recorded.

## 0.1.0-alpha.1

Initial compiler, checked effects, pure tests, CLI, native builds through Rust, and sequential record/replay.

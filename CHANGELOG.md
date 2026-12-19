# Changelog

## Unreleased

- Emit independent locals and typed comparisons for scalar C11 code. Checked integer operations and short-circuit evaluation are unchanged.
- Share string literals, avoid temporary containers in text operations and reduce allocation pressure when immediately consuming a lookup or integer parse with `unwrap_or`.
- [Compare the C11 backend with 0.7.0](benchmarks/results/c11/README.md), including timing, compiler output size and allocation counts.

## 0.7.0 · December 19, 2026

- Build local PE, Mach-O and ELF executables with [`--target native`](docs/backends.md). The `host` path emits C11 from checked Krygo and invokes a local GCC or Clang driver.
- Run [Vértice](examples/vertice/README.md) without `rustc`, including profile migration, JSON validation, payout history, backups and recovery.
- Manage UTF-8 strings, floats, arrays, lists, maps, records, variants, generics and `?` in a new runtime. Inspect its mark-and-sweep collector with `KRYGO_MEMORY_STATS=1`.
- Fold checked constants, simplify branches and retain arithmetic traps on direct targets. Use callee-saved x86-64 registers for frequently read values.
- Select `host` and `elf` in VS Code, cache linked host images and measure all four compiler configurations in the benchmark suite.

### Compatibility

`rust` remains the default and provides tasks, networking, clocks, TLS and record/replay. `native` now follows the build host. Use `--target elf` to request the standalone Linux x86-64 encoder on any platform. The C object ABI and `--link` remain Linux x86-64 features.

## 0.6.0 · December 19, 2026

- Generate [native code and WebAssembly](docs/backends.md) directly from checked scalar programs. Run tests on either target and choose the backend in VS Code.
- Link C objects or archives explicitly with `--link`. Export public integer functions with `--target object` and emit C headers with `--header`.
- Reuse generated function bodies with `--incremental DIR`. The Rust target can also use incremental compilation.
- Compare checked workloads across three Krygo targets, Rust, Go, C++ and Python using the [benchmark runner](benchmarks/README.md).

### Compatibility

The default backend and trace format are unchanged. `extern` is now a keyword. Rename existing identifiers with that spelling. The direct encoders cover a scalar subset and report `E101` for unsupported constructs. `E100` covers foreign declaration and linkage restrictions. The initial native and object formats target Linux x86-64.

## 0.5.0 · December 19, 2026

- [Task batches](docs/concurrency.md) support clock access, file reads and outbound requests. Results and per-item replay logs follow input order. `try_map` skips later groups after a failure.
- [Native HTTPS](docs/server.md#https) uses an optional locked rustls build. Certificates and private keys are supplied at runtime.
- [Package resolution](docs/projects.md#transitive-dependencies) follows local and Git manifests, detects cycles and conflicting names, and prunes unreachable pins.
- [Go to Definition](docs/tooling.md) works through the compiler and F12 in VS Code. CI tests the packaged extension and stages native compilers with checksums for three desktop platforms.

### Compatibility

Ordinary builds still use `rustc` alone. Existing pure task APIs and version 1 traces keep their behavior. Use `krygo update NAME` to adopt a remote manifest omitted from a 0.4 snapshot. Local manifests now participate in resolution, so conflicting aliases need distinct names.

## 0.4.0 · December 19, 2026

- [Concurrency](docs/concurrency.md) adds `Task<T>` and `std::task` with bounded workers, repeated joins and ordered parallel maps.
- [Remote Git dependencies](docs/projects.md) add revision and range selection, a source cache, `krygo.lock`, `fetch --locked` and `update`.
- [Developer tools](docs/tooling.md) add `krygo fmt`, checks from stdin, JSON diagnostics, and a [VS Code extension](editors/vscode) packaged and tested in CI.
- [HTTP serving](docs/server.md) adds the `Listen` effect, exact bind grants, request and response types and offline replay. The [Vértice API](examples/vertice/api.kg) reuses the validated championship profile.

### Migration from 0.3

`Task`, `HttpRequest` and `HttpReply` are now built-in types. Rename conflicting user declarations. Outbound `Network` access does not imply `Listen`. Existing local packages and version 1 traces remain supported. New traces can include HTTP server events.

## 0.3.0 · December 19, 2026

- [Local packages](docs/projects.md) add `krygo.toml`, namespaces, `import … as …`, directory entry points and `new --lib`, `init`, `info`, `add` and `remove` commands.
- The [standard library](docs/stdlib.md) adds `std::text`, `std::math`, `std::json`, `std::fs` and `std::http`. File and network APIs return typed results. Programs declare `FileRead`, `FileWrite` and `Network` and receive explicit runtime grants.
- [Replay](docs/replay.md) compares file paths, URLs and payloads and reuses recorded successes and errors without repeating external operations.
- [Vértice](examples/vertice/README.md) saves a versioned JSON profile, imports V1 histories, checks credits and preserves the previous save for manual recovery.

### Migration from 0.2

`Json` and `HttpResponse` are new type names. The compiler reserves the `__kg_mod_` prefix for internal declarations. Imported test names now include the module path. Sibling imports and existing trace version 1 recordings still work. The Rust API adds `compile_package`. Multi-segment imports pass logical paths like `league::score` to the loader. Live HTTP requests use the platform curl executable.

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

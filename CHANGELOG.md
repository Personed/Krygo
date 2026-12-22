# Changelog

## 1.4.0 · Unreleased

- Compile ordered maps, generic functions and data, enums, floating-point arithmetic and the Vértice command rules directly. Reclaim eligible temporary allocations, grow Wasm memory on demand and explain target selection.
- Reuse typed functions across compiler sessions with an explicit trusted cache. Generate large sets of independent fragments concurrently and size C11 list builders from loop bounds.
- Add pure parallel HTTP handlers, queue deadlines, listener metrics, per-method client grants and cancellation of nested tasks.
- Inspect replay positions, breakpoints, locals, stack frames and the first difference between recordings from the CLI or the VS Code debugger.
- Add doctor, watch, lint, LCOV output and seven modules for seeded data, UUIDs, regex, CSV, URLs, tests and task coordination.

See the [1.4 guide](docs/1.4.md) for examples, limits and upgrade instructions.

## 1.3.0 · December 22, 2026

- Keep typed functions in a compiler session, check affected callers, parse independent modules concurrently and compact the check cache.
- Build more native and Wasm programs with dynamic UTF-8, typed lists, nested records and optional or fallible values.
- Bound concurrent HTTP I/O, control idle and handler deadlines, drain requests and use route and Bearer checks. Add deadlines and cooperative cancellation to task batches.
- Step through recorded events, stop at a prefix, inspect statistics and timelines and export redacted reports. Browse recordings from VS Code.
- Add time, environment, path, byte, encoding and structured logging modules. Grant environment variables by name.
- Reuse C11 allocation classes and temporary buffers, skip nonescaping aggregates and report collection pauses.

Rebuild existing programs and start with a fresh check cache. Existing project files and version 1 recordings remain compatible. The HTTP worker pool is opt-in.

See the [1.3 guide](docs/1.3.md) for examples, limits and compatibility. The [benchmark report](benchmarks/results/v1.3.0/final-check/README.md) compares Linux, Windows and macOS with 1.2.0.

## 1.2.0 · December 21, 2026

- Record and replay console, clock and file events on the C11 runtime. Inspect, verify and compare version 1 logs from the CLI. Replay mismatches include source locations.
- Compile finite UTF-8 choices, flat records and small fixed arrays directly. The optimizer prioritizes frequently used loop variables and discards unused pure operations while retaining arithmetic traps.
- Opt into persistent HTTP/1.1 connections, chunked requests, streaming responses and configurable socket timeouts. Cancel spawned tasks cooperatively.
- Check multiple unsaved modules, complete missing imports, display inlay hints, preview recordings and apply checked declaration refactors. Save JSON benchmark reports with `--report`.
- Reuse bounded HTTP request and response buffers and avoid redundant copies when matching values, iterating over unchanged lists and reading UTF-8 JSON strings.
- Pack the embedded language service, batch JSON symbol output, reuse unchanged function indexes and tune C11 text, ordered maps and garbage collection.

See the [1.2 guide](docs/1.2.md) for limits and [paired measurements](benchmarks/results/v1.2.0/README.md) for build and execution tradeoffs.

## 1.1.0 · December 20, 2026

Krygo 1.1.0 brings function-level checks, a language server and workspace commands to existing 1.0 projects. [Rebuild your programs](docs/compatibility.md) to pick up the runtime changes. Source files, manifests, lockfiles and recordings keep their existing formats.

- Track changed functions with compact source ranges and grouped hashes. Revalidate affected imports and reuse diagnostics.
- Use the [language server and VS Code extension](docs/1.1.md) for completions, signatures, hover documentation, references, rename and effect fixes.
- Manage packages and workspaces with `publish`, `outdated`, `workspace`, `doc`, `clean` and `bench`.
- Compare independent compiler builds, inventory dependencies and verify signed release manifests and build provenance.
- Build the compiler without full LTO or runtime serialization dependencies. Generated Rust programs include only the input and text or math helpers they use.
- Reuse bounded HTTP frame buffers and parsed headers, preserve TLS shutdown and finish successful plain HTTP writes on Windows. Keep the existing replay checks and request limits.

[Compare 1.1.0 with 1.0.2](benchmarks/results/v1.1.0-perf/README.md) across Linux, Windows and macOS, including raw measurements, cache costs and HTTP slowdown warnings.

## 1.0.2 · December 20, 2026

Krygo 1.0.2 speeds up large lists, race simulations and the Vértice championship. Rebuild existing programs to use the new code generation. Source files, manifests, lockfiles and recordings remain compatible with 1.0.1.

- [PR #13](https://github.com/Personed/Krygo/pull/13) reduces build overhead for standalone Rust programs, packs compiler resources more efficiently and improves integer loops, map updates and text processing.
- [PR #14](https://github.com/Personed/Krygo/pull/14) lets the Rust backend stream a list directly into an update and sum when both snapshots stay local and every generated element is safe. It also avoids copying the player profile on each Vértice update.
- Small, pure recursive functions can inline one more level. Bounded modular loops can overlap successive calculations. The compiler preserves checked arithmetic and the order and source locations of failures.

In [paired measurements against 1.0.1](benchmarks/results/pr-14/README.md), updating and summing 2,097,152 entries took **22.5% to 65.9% less time** across the three platforms. The 720-race championship took **14.9% to 21.4% less time**. Short list timings varied on macOS. See the [upgrade guide](docs/compatibility.md) for rebuild and replay instructions.

## 1.0.1 · December 20, 2026

[PR #12](https://github.com/Personed/Krygo/pull/12) makes the compiler smaller and speeds up project checks and generated programs. Rebuild existing projects to use the optimizations. The source language, project files, lockfiles and recordings remain compatible with 1.0.0.

- The compiler packs the Rust and C sources it embeds. It borrows unescaped string literals and avoids repeated lookups when checking types and indexing modules.
- The default Rust backend can keep just the last value of an append-only integer list. It can combine a list update and a sum in one pass when later code needs neither snapshot. Checked arithmetic preserves the order and source locations of errors.
- Read-only integer map reductions can use the value at the current key directly. Programs also copy fewer strings and records and omit worker scheduling code when they do not import tasks.

Across ten programs using the default backend, median build time fell by **8.8% on Linux, 6.9% on Windows and 6.5% on macOS** relative to 1.0.0. Median process time fell by **9.5%, 1.9% and 4.9%**, respectively. The compiler executable shrank by 1.6% to 2.4%. Small programs can be sensitive to process startup. See the [paired measurements and exceptions](benchmarks/results/v1.0.1/README.md) and the [upgrade guide](docs/compatibility.md).

## 1.0.0 · December 20, 2026

[PR #11](https://github.com/Personed/Krygo/pull/11) improves build times and generated programs while keeping the source, project and trace formats from 0.9.2. Follow the [upgrade guide](docs/compatibility.md) to rebuild and replay an existing application.

- The Rust backend inlines up to three levels of small branching recursive functions. Arithmetic still checks for overflow at the original source position. Conditional increments select the value and its diagnostic site together.
- Ordered maps use one search when an integer update reads the same key. Keys are snapshotted for iteration. The compiler avoids unnecessary copies of local return values, strings and fallback values.
- Plain optimized Rust builds use level 2 optimization and abort on internal Rust panics. Language errors still produce diagnostics. Programs share recording code and can omit nested worker trace handling when they do not import tasks.
- The compiler builds with eight code generation units and full link-time optimization. CI checks recordings across versions on Linux, Windows and macOS. [Reproduce the paired comparisons](benchmarks/README.md#compare-two-c11-builds).

For ten programs using the default Rust backend, the median reduction in build time was **15.8% on Linux, 14.2% on Windows and 14.5% on macOS**. The median reduction in process time was 21.1% on Linux, 10.1% on Windows and 17.4% on macOS. On the Linux Intel Xeon 6973P-C runner, Fibonacci took 57.1% less time and the map workload took 35.5% less than with 0.9.2. Both also finished faster than with 0.9.1 on that runner. [Read the paired results](benchmarks/results/v1.0/README.md) and [check the original CI run](https://github.com/Personed/Krygo/actions/runs/50600078014).

## 0.9.2 · December 20, 2026

[PR #10](https://github.com/Personed/Krygo/pull/10) reduces build time and avoids copying collections in generated programs. Existing projects get the changes on their next build.

- The default Rust backend includes file, JSON and HTTP implementations only when imported. It borrows text and immutable function arguments, shares a replay parser and preserves snapshots when updating a list or array in place with `xs = set(xs, i, value).unwrap_or(xs)`.
- Direct builds write completed images to new files without an intermediate copy. The x86-64 backend reduces loop branches and uses a narrower divide when both operands fit the unsigned 32-bit range. C11 reuses separator positions in short records and checks integer bounds while parsing.
- [Run paired benchmarks](benchmarks/README.md#compare-two-c11-builds) with `--with-rust` and `--with-vertice` to include the default backend and a 720-race championship.

In the [final comparison with 0.9.1](https://github.com/Personed/Krygo/actions/runs/50547734609), the median reduction in build time across ten programs using the default backend was **21.4% on Linux, 16.7% on Windows and 19.2% on macOS**. Vértice ran in 35.3% to 41.5% less time. On the Linux Intel Xeon runner, Fibonacci and the map benchmark took 18.0% and 13.8% longer to run, respectively.

## 0.9.1 · December 19, 2026

[PR #9](https://github.com/Personed/Krygo/pull/9) speeds up incremental checks after edits and makes the compiler smaller. Run `krygo check --incremental target/checks` before and after editing a function, or enable `krygo.incrementalChecks` in VS Code.

- When you edit only function or test bodies, Krygo checks the edited modules and reuses the other bodies. It still validates imports, package metadata and declarations. Changes outside the bodies trigger a [full check](docs/tooling.md#incremental-checks).
- A failed check preserves the last successful cache. Module counts go to stderr, so tools can still read JSON diagnostics from stdout, including for unsaved buffers.
- The compiler borrows token text, releases intermediate data earlier and uses link-time optimization. Unexpected internal Rust panics abort the release CLI. Ordinary errors still produce diagnostics. Build settings for Krygo programs are unchanged.

In the [49-module benchmark](benchmarks/results/incremental/README.md), checking after one function edit in a transitive dependency took 56.8% less time on Linux, 46.1% less on Windows and 36.8% less on macOS than in 0.9.0. The compiler executable shrank by 28.9% to 42.2%. The check cache grew from 4,052 to 9,083 bytes for this project.

## 0.9.0 · December 19, 2026

[PR #8](https://github.com/Personed/Krygo/pull/8) brings package discovery and workspace tools to Krygo. Run `krygo search championship` to find the scoring library. In a project, use `krygo add scoring` to install it and `krygo tree` to inspect the pinned revision.

- Search a [Git-hosted package registry](docs/projects.md#package-registry), install a named library and inspect the dependency graph with `krygo tree --json`. Projects store ordinary Git sources and keep the existing lock format.
- Reconcile compatible stable tags and ranges for shared dependencies. Validate the full graph before editing project files and restore exact revisions offline from a verified cache.
- Use [incremental checks and project symbols](docs/tooling.md#incremental-checks) from the CLI and VS Code. Search declarations across workspaces and inspect dependencies in the editor.
- Compare [full checks, repeated checks and transitive edits](benchmarks/results/v0.9/README.md) on 24 packages. Normalize file order, modes and timestamps in compiler ZIP archives.
- Speed up [native loops and recursive calls](benchmarks/results/native-runtime/README.md) on Windows x86-64, macOS ARM64 and Linux x86-64. Reuse comparison flags and result registers, select constant increments and skip redundant divisor checks for proven positive counters.
- Preserve short-circuit evaluation in compound loop tests and exercise the four scalar benchmarks with the external C compiler disabled.

Upgrading from 0.7.1 also gives you the [0.8.0 changes](CHANGELOG.md), including direct cross-compilation to ELF, PE and Mach-O. Enable incremental checking with `krygo check --incremental target/checks`. An unchanged project can reuse a successful check. A changed module triggers a full check.

## 0.8.0 · December 19, 2026

- Build [Windows x86-64 PE and macOS ARM64 Mach-O](docs/backends.md#cross-compiling-scalar-programs) directly from any compiler host. Add ad hoc Mach-O signing, per-function caching, automatic native selection and VS Code target settings.
- Inline short scalar helpers in loops and reuse the current frame for final self-calls. Keep overflow, division and assertion errors observable.
- Borrow collection arguments across scalar C11 calls, reserve map literal storage once and reuse the lookup position in checked map updates.
- Compare [ten C11 and four native workloads](benchmarks/results/v0.8/README.md) against the pull request base. Exercise large frames, multi-page UTF-8 output, long tail recursion and collection snapshots.

- Reduce generated C for scalar programs, avoid temporary lists in literal joins and cache Unicode scalar counts. Reuse small dead blocks for one collection interval and expose `KRYGO_GC_STATS` for tracking retained memory.
- Add paired [race feed](benchmarks/host/strings.kg) and [telemetry](benchmarks/host/gc.kg) benchmarks with independent Python checksums. See the [C11 compilation, execution and memory results](benchmarks/results/text-gc/README.md).
- Reuse unshared list, array and ordered map storage for C11 self-assignments while preserving snapshots and iteration order. See the [paired measurements for lap lists and score tables](benchmarks/results/collections/README.md).
- Reduce C11 build time and executable size with typed scalar calls, fewer temporary roots and compact Unicode tables. Optimized builds still use `-O2`.
- Print integers and booleans without managed allocations. Specialize indexed lookups, string equality, nonempty literal delimiters and equal-width replacements.
- [Compare against 0.7.1](benchmarks/results/c11-builds/README.md) on Linux, Windows and macOS. Test both case conversions on every isolated non-ASCII Unicode scalar.

## 0.7.1 · December 19, 2026

[PR #2](https://github.com/Personed/Krygo/pull/2) speeds up programs compiled with the C11 backend. Use `--target host` to select it explicitly. The default backend remains `rust`.

- Scalar code uses independent locals and typed comparisons. Checked arithmetic and short-circuit evaluation are unchanged.
- UTF-8 operations share string literals and avoid temporary containers. Calling `unwrap_or` directly on a lookup or integer parse also avoids allocations.
- A new regression test compares C11 and Rust output for 4,000 UTF-8 inputs on Linux, Windows and macOS.

In [paired Linux benchmarks against 0.7.0](benchmarks/results/c11/README.md), filtering 100,000 lap records ran **1.89–2.25× faster** with **69.2% fewer allocator calls**. Transforming multilingual labels ran **1.98–2.65× faster** with **65% fewer calls**. Peak managed memory changed by at most 1.1%. Both text programs took 10–19% longer to compile and produced larger binaries.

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

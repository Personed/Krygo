# Roadmap

Krygo's goal is to keep effects visible as programs grow. For a proposed feature, consider how it reads, how failures are diagnosed and what a recording must contain to replay it. Future milestones are proposals without release dates.

## 1.4.0 candidate

- [Run the Vértice command rules without an external compiler](native14.md) and inspect arena usage.
- [Debug a recording, test coverage and retain typed functions](1.4.md).
- [Use the new standard modules](services14.md), dispatch pure requests in parallel and inspect service metrics.

## Implemented in 1.3.0

- [Try the compiler server, replay controls, bounded HTTP workers and standard modules](1.3.md).
- Build dynamic text and typed lists with direct encoders.
- [Compare the same workloads on three operating systems](../benchmarks/results/v1.3.0/final-check/README.md), including idle peers, sustained memory use and large recordings.

## Implemented in 1.2.0

- [Run the direct encoders with UTF-8, records and arrays](1.2.md), compare recordings between Rust and C11, and inspect traces offline.
- Stream HTTP responses, reuse connections and request worker cancellation.
- Edit multiple unsaved sources, add imports, refactor declarations and [review measurements against 1.1.0](../benchmarks/results/v1.2.0/README.md).

## Implemented in 1.1.0

- [Check individual functions and use editor assistance](1.1.md) across a workspace.
- Maintain Git catalogs and generate package documentation.
- [Compare Vértice HTTP performance and compiler hashes](../benchmarks/results/v1.1.0-perf/README.md) across independent runners. Publish the dependency inventory and signed checksum manifest with release artifacts.

## Implemented in 1.0.2

- Standalone Rust programs build with less linking overhead. The compiler also packs embedded resources more efficiently.
- The Rust backend can stream list updates and sums, move an owned match payload on its last use and overlap bounded modular calculations. The [comparison with 1.0.1](../benchmarks/results/pr-14/README.md) covers Linux, Windows and macOS.

## Implemented in 1.0.1

- The compiler packs embedded sources, borrows string tokens and reduces repeated name and type lookups.
- The Rust backend eliminates intermediate lists and redundant map lookups when the original ordering and values can be preserved. The [comparison with 1.0.0](../benchmarks/results/v1.0.1/README.md) covers both short programs and larger inputs.

## Implemented in 1.0.0

- [Upgrading from 0.9.2](compatibility.md) preserves source, manifest, lockfile and trace formats. Pull requests check replay in both directions on the three release platforms.
- The Rust backend reduces copying and repeated map lookups, inlines bounded recursion and combines conditional increments. The compiler itself builds with eight code generation units and full link-time optimization.

## Implemented in 0.9.2

- The default backend skips unimported runtime modules and borrows immutable function inputs. Direct builds write completed executables to new files in one step.
- [Paired benchmarks](../benchmarks/README.md#compare-two-c11-builds) cover the default Rust backend and the Vértice championship on Linux, Windows and macOS.

## Implemented in 0.9.1

- The compiler reuses unchanged modules’ bodies [after local edits](tooling.md#incremental-checks). [Paired benchmarks](../benchmarks/results/incremental/README.md) track check times, compiler size and cache costs on Linux, Windows and macOS.

## Implemented in 0.9.0

- A [Git-hosted registry](projects.md#package-registry) supports discovery and installation. Shared dependencies reconcile compatible stable requirements and expose an offline graph.
- [Incremental checks and workspace symbols](tooling.md#incremental-checks) work in the CLI and VS Code. [Paired benchmarks](../benchmarks/README.md#package-and-editor-benchmarks) measure repeated checks and edits separately.
- Compiler ZIPs normalize metadata and ordering. CI checks that changing input timestamps and order preserves archive bytes.

## Implemented in 0.8.0

- [Direct cross-compilation](backends.md#cross-compiling-scalar-programs) produces ELF, PE and Mach-O executables. The local scalar backend runs without an external compiler, assembler or linker on all three release platforms.
- The direct optimizer inlines small helpers in loops and eliminates final self-calls. C11 programs borrow collections across scalar calls and reuse map lookup positions.
- [Paired measurements](../benchmarks/README.md#compare-two-c11-builds) cover native output and C11, including collection updates and reads through function calls.

## Implemented in 0.7.1

- The C11 backend simplifies scalar comparisons, shares string literals and avoids temporary allocations. [Paired measurements](../benchmarks/results/c11/README.md) track runtime, allocation counts and build costs against 0.7.0.
- Linux, Windows and macOS compare C11 output with Rust on a shared set of 4,000 UTF-8 inputs.

## Implemented in 0.7.0

- [Local executables](backends.md#native-applications) use GCC or Clang for Windows, macOS and Linux. The direct x86-64 and Wasm encoders remain available.
- The Krygo heap supports UTF-8, collections and structured values. The [Vértice championship](../examples/vertice/README.md) runs with console input, JSON and directory grants without a Rust toolchain.
- Checked scalar optimization and x86-64 register allocation run before encoding. The benchmark runner also measures the host path.

## Implemented in 0.6.0

- [Direct targets](backends.md) emit Linux x86-64 executables, ELF objects and WebAssembly for scalar programs.
- The C ABI supports integer functions in both directions, generated headers and a checked `Foreign` effect.
- Incremental builds can reuse function code while validating the full project. VS Code can select the backend.
- [Benchmarks](../benchmarks/README.md) check output and report build time, execution time, peak resident memory and artifact size on Linux.

## Implemented in 0.5.0

- [Task batches](concurrency.md#batches-with-effects) support controlled I/O, failure boundaries and replay in input order.
- [HTTPS](server.md#https) uses TLS 1.3 with runtime certificates.
- [Dependencies](projects.md#transitive-dependencies) resolve transitively with one source per alias and verified offline snapshots.
- [Editor navigation](tooling.md) resolves local and imported declarations. CI provides downloadable compilers and the tested VSIX.

## Implemented in 0.4.0

- [Concurrent pure tasks](concurrency.md) support bounded spawning, joining and ordered parallel mapping.
- [Git dependencies](projects.md#remote-git-packages) support pinned commits, version selection, verified caching and updates.
- A [parser-based formatter and JSON diagnostics](tooling.md) power the [VS Code extension](../editors/vscode).
- A [native HTTP server](server.md) supports explicit bind grants, replay and the Vértice profile API.

## Implemented in 0.3.0

- [Projects](projects.md) support namespaces, aliases, project manifests, local dependencies and application or library templates.
- The [standard library](stdlib.md) includes text, math, JSON, bounded files and HTTP. The runtime checks directory and origin grants and records both successful and failed operations.
- [Vértice](../examples/vertice/README.md) migrates its old journal to a versioned JSON profile, verifies standings and payments from race history, and supports backup and recovery.

## Implemented in 0.2.0

- A typed intermediate representation separates semantic checks from the bootstrap Rust emitter.
- Lists, fixed arrays and ordered maps support iteration and checked lookup.
- Generic functions, records and enums support exhaustive matching, `Option`, `Result` and early propagation.
- Sibling modules have explicit exports, cycle diagnostics and shared project tests.
- The [Vértice championship](../examples/vertice/README.md) runs three calendars and exercises recovery, standings, rewards and replay.

The previous alpha introduced native executables, typed bindings, effect declarations, pure tests and console/clock replay. See the [changelog](../CHANGELOG.md) for compatibility details.

## Tools and performance

- Reduce the size and cold-start cost of persistent semantic caches.
- Reclaim more loop-carried collections and support direct Float formatting. Explore more shared replay operations across runtimes.
- Extend service comparisons to authenticated and streaming workloads as backend coverage grows.

## Research

- Measure cancellation latency in mixed task trees and under sustained HTTP load.
- Explore state snapshots for faster seeking and redaction of replayable recordings.
- Try the same core library in a service and a graphical application before committing to a UI toolkit.

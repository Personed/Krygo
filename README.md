# Krygo

**A native language for programs you can replay.**

[Get started](#get-started) · [Language guide](docs/language.md) · [Standard library](docs/stdlib.md) · [Projects](docs/projects.md) · [Vértice](examples/vertice/README.md) · [Replay](docs/replay.md) · [Benchmarks](benchmarks/results/README.md) · [Roadmap](docs/roadmap.md) · [Português](docs/pt-BR.md)

Krygo is a statically typed programming language. Functions declare access to the console, clock, files and network. Record a run once, change the code, and replay it to find the first event that changed.

```rust
fn greeting(name: String) -> String {
    return "Welcome, {name}!"
}

fn main() uses Console, Clock {
    print("Driver name?")
    let name = input()
    let timestamp = now_ms()
    print(greeting(name))
    print("Registered at {timestamp}")
}

test "names keep their accents" {
    assert_eq(greeting("João"), "Welcome, João!")
}
```

This is [a complete program](examples/session.kg). The greeting has no external effects. The compiler checks that every caller of an effectful function declares the effects it uses, including indirect calls.

## Krygo 1.4.0 candidate

[Build from this branch](docs/1.4.md) to compile the Vértice scoring and command rules directly, inspect a recording in VS Code, preserve typed functions between sessions or test pure parallel HTTP handlers. The guide covers the new standard modules, LCOV reports, memory accounting and backend limits. The stable downloads below remain at 1.3.0.

[Compare 1.4.0 with 1.3.0](benchmarks/results/v1.4.0/README.md) on Linux, Windows and macOS. The ordered map example built 95.8–99.2% faster, while clean builds of the compiler itself took 13.2–17.0% longer. The report includes repeat runs for HTTP and native map execution.

## Krygo 1.3.0

[Explore the 1.3 guide](docs/1.3.md). Keep the checker running between edits, step through a recording, export a redacted timeline or serve multiple HTTP connections with a bounded worker pool. The direct backends can build more programs with UTF-8 strings, lists and nested records. [Compare 1.3.0 with 1.2.0](benchmarks/results/v1.3.0/final-check/README.md) or [run the scale tests](benchmarks/scale.md).

### Downloads

[Linux x86-64](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0-linux-x86_64.zip) · [Windows x86-64](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0-windows-x86_64.zip) · [macOS ARM64](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0-macos-arm64.zip) · [VS Code](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0.vsix) · [Benchmarks](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0-benchmarks-linux-x86_64.zip) · [SHA256SUMS](https://github.com/Personed/Krygo/releases/download/v1.3.0/SHA256SUMS) · [Sigstore](https://github.com/Personed/Krygo/releases/download/v1.3.0/SHA256SUMS.sigstore.json) · [SBOM](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0.spdx.json)

[Read the release notes](https://github.com/Personed/Krygo/releases/tag/v1.3.0), [verify the signature](docs/1.1.md#reproduce-and-verify) and [rebuild your programs](docs/compatibility.md). Krygo 1.3 preserves 1.2 source, package and recording formats.

## Krygo 1.2.0

[Download 1.2.0](https://github.com/Personed/Krygo/releases/tag/v1.2.0). [Read the 1.2 guide](docs/1.2.md) and [compare performance with 1.1.0](benchmarks/results/v1.2.0/README.md). Record a session with C11, replay it with Rust, inspect the first difference, or run the [direct driver](examples/native/driver.kg) and [streaming HTTP server](examples/stream.kg).

## Krygo 1.1.0

The [1.1 guide](docs/1.1.md) covers function-level checks, the language server, workspace commands and reproducible builds. Start `krygo lsp` with Node.js 20 or later, or install the VS Code extension with the built-in service.

In [60 paired edits per platform](benchmarks/results/v1.1.0-perf/README.md) on revision `5dc627f`, checking one changed function in a 1,936-function module took **74.9% less time on Linux, 42.2% less on Windows and 45.9% less on macOS** than with 1.0.2. The cache for that project now occupies 16,318 bytes, down from 237,892 in the first candidate. The 1.0.2 cache used 9,083 bytes. The report covers compiler size, clean builds, independent repeats and HTTP latency.

## Krygo 1.0.2

[Download 1.0.2](https://github.com/Personed/Krygo/releases/tag/v1.0.2).

Against [v1.0.1](https://github.com/Personed/Krygo/releases/tag/v1.0.1), updating and summing 2,097,152 list entries took **22.5% to 65.9% less time** across Linux, Windows and macOS. The 720-race Vértice championship took 14.9% to 21.4% less time. Fibonacci ran in 11.2% less time on Linux and Race in 41.3% less time on macOS ARM64. These default-backend measurements include process startup. [Compare both baselines, build costs and raw samples](benchmarks/results/pr-14/README.md).

## Krygo 1.0.1

[Download 1.0.1](https://github.com/Personed/Krygo/releases/tag/v1.0.1) and rebuild your programs. Existing 1.0.0 projects and recordings need no changes. The compiler uses less disk space, checks projects faster and avoids redundant list copies and map lookups in generated Rust.

In the [comparison with 1.0.0](benchmarks/results/v1.0.1/README.md), the median time to compile ten programs fell by **8.8% on Linux, 6.9% on Windows and 6.5% on macOS**. Running `krygo check` on a project with 49 modules took 13.4% to 30.7% less time.

## Krygo 1.0.0

Rebuild your 0.9.2 projects to use the new optimizations. Existing source files, package locks and version 1 recordings keep their formats. See [upgrading to 1.0](docs/compatibility.md) for a replay check you can run before replacing an executable.

The default backend inlines small recursive calls, combines map lookups with updates and reduces copying when working with strings and collections. Conditional increments keep their original overflow diagnostics. [Compare two compilers](benchmarks/README.md#compare-two-c11-builds) on the same machine.

For ten programs using the default Rust backend, the median reduction in build time was **15.8% on Linux, 14.2% on Windows and 14.5% on macOS**. The median reduction in process time was 21.1% on Linux, 10.1% on Windows and 17.4% on macOS. On the Linux Intel Xeon 6973P-C runner, Fibonacci took 57.1% less time and the map workload took 35.5% less than with 0.9.2. Both also finished faster than with 0.9.1 on that runner. [Results and raw samples](benchmarks/results/v1.0/README.md).

## Krygo 0.9.2 · Faster builds and fewer copies

The default Rust backend skips runtime modules that your project never imports. Functions can read lists, maps and records without copying them. Updating one list element can reuse storage while keeping earlier snapshots intact.

In the [final benchmarks against 0.9.1](https://github.com/Personed/Krygo/pull/10), all ten programs compiled in less time with the default backend. The median reduction per program was **21.4% on Linux, 16.7% on Windows and 19.2% on macOS**. The separate [Vértice championship](examples/vertice/README.md) ran in 35.3% to 41.5% less time. Fibonacci and the map benchmark took longer on the Linux runner. [Reproduce the comparison](benchmarks/README.md#compare-two-c11-builds).

## Krygo 0.9.1 · Faster incremental checks and a smaller compiler

Run `krygo check --incremental target/checks` before and after editing a function. If only function or test bodies change, Krygo checks the edited modules and reuses the remaining bodies. Changes to declarations or imports trigger a full check. See [cache behavior and diagnostics](docs/tooling.md#incremental-checks).

On a 49-module project, checking after a transitive function edit took **56.8% less time on Linux**, **46.1% less on Windows** and **36.8% less on macOS** than 0.9.0. The release CLI shrank by 28.9% to 42.2%. [See the raw samples, cache cost and compiler rebuild times](benchmarks/results/incremental/README.md).

## Krygo 0.9.0 · Packages and development tools

Find the [scoring library](docs/projects.md#package-registry) with `krygo search championship` and install it with `krygo add scoring`. Compatible version ranges share one pin. Inspect the offline graph with `krygo tree --json`. Commit the manifest and lock together.

Run `krygo check --incremental target/checks` to reuse a successful check of an unchanged project. `krygo symbols --json` lists declarations across reachable modules. [VS Code](editors/vscode/README.md) adds workspace symbol search, dependency inspection and optional incremental diagnostics. [Read how changes invalidate the cache](docs/tooling.md#incremental-checks).

On a 24-package project, a repeated check with no edits took **91.5% less time on Linux**, **63.4% less on Windows** and **55.9% less on macOS** than a full 0.8.0 check. In 0.9.0, any source edit triggers a full check. [See the costs after edits, executable sizes and raw timings](benchmarks/results/v0.9/README.md).

## Native performance after 0.8.0

Compared with the merge of [#6](https://github.com/Personed/Krygo/pull/6), native process time fell **23.1% on Windows x86-64**, **29.1% on macOS ARM64** and **30.9% on Linux x86-64**. These are geometric means of the ratios of four program medians on GitHub Actions. Both versions generated direct machine code. [See the results, C11 comparison and raw samples](benchmarks/results/native-runtime/README.md).

## Krygo 0.8.0

Build the same [scoring program](examples/native/main.kg) for Linux, Windows and Apple silicon from any of the three systems. A prebuilt Krygo compiler can generate these [scalar programs](docs/backends.md#direct-language-subset) on its own.

```sh
krygo build examples/native/main.kg --target elf
krygo build examples/native/main.kg --target pe
krygo build examples/native/main.kg --target macho
krygo run examples/native/main.kg --target native
```

The three builds produce `main.elf`, `main.exe` and `main.macho`. The last command selects the local format and prints `Vértice · 68 points`. For lists, maps, files and other managed values, `native` still uses a C compiler. The full Rust backend remains the default.

The direct encoders inline short helpers in loops and turn final self-calls into loops. The C11 backend can read a collection across a scalar call without forcing a copy on the next update. [See the paired benchmarks](benchmarks/results/v0.8/README.md) and [reproduction steps](benchmarks/README.md#compare-two-c11-builds).

Across four scalar programs, native build times fell **94.1% on Windows** and **94.4% on macOS**. Execution took **24.7% and 49.3% longer** respectively than the earlier C11 builds. On Linux CI the scoring helper benchmark ran **2.10× faster**. These changes are relative to the merged base of 0.8. Use `--target host` to compare your program with the optimized C11 path.

### C11 improvements since 0.7.1

The [nine-program comparison](benchmarks/results/text-gc/README.md) measures C11 compilation, UTF-8 and garbage collection after the collection changes below. On the Linux CI runner, the geometric mean of build times fell **12.0%**. The multilingual race feed ran **3.17× faster** and the telemetry workload **1.27× faster**. In the latter test, allocator calls dropped from 500,335 to 6,809. Peak managed memory including cached blocks rose from 165,568 to 166,624 bytes. The largest build regression was the macOS race feed (+22.2%).

The preceding collection changes let the compiler reuse storage when a program updates its own lists, arrays and ordered maps. In [paired collection benchmarks](benchmarks/results/collections/README.md) on Linux, Windows and macOS, the 4,096-lap list ran **6.71–31.84× faster** and the score table ran **4.72–19.69× faster**. The score table took **4.1–17.7% longer to compile**. These measurements compare development commits after 0.7.1.

See the [comparison with 0.7.1](benchmarks/results/c11-builds/README.md) for build times, executable sizes and runtime measurements on Linux, Windows and macOS. Use `--target host` to select C11 on every platform.

## New in 0.7.1

The C11 backend now shares UTF-8 literals, uses fewer temporary allocations and emits simpler scalar code. On two Linux hosts, filtering 100,000 lap records ran **1.89–2.25× faster** than in 0.7.0 and made **69.2% fewer allocator calls**. See the [paired benchmarks](benchmarks/results/c11/README.md) for build costs, binary sizes and raw samples.

## Native applications

Build and play the [Vértice championship](examples/vertice/README.md) on **Windows, macOS and Linux** without `rustc`. A prebuilt Krygo compiler translates the checked program to C11 and calls GCC or Clang. Use MinGW-w64 GCC on Windows. Once built, the executable can run without either compiler.

From the repository root, run a full season in a POSIX shell.

```sh
mkdir cup-saves
krygo test examples/vertice --target native
krygo build examples/vertice --target native -o vertice
./vertice --allow-read cup-saves --allow-write cup-saves < examples/vertice/season.txt
```

The player earns **68 points and 13,350 credits**. Run the same executable again with the two directory grants. Enter `table 0` to inspect the saved result, then `end` to quit. See the [PowerShell commands](examples/vertice/README.md) for Windows.

The C11 runtime supports UTF-8 strings, floats, arrays, lists, ordered maps, records, generics, enums, JSON and permissioned files. Krygo tracks live values and reclaims unreachable allocations. Set `KRYGO_MEMORY_STATS=1` to see the managed heap peak and collection count on stderr. Add `KRYGO_GC_STATS=1` to see block reuse and the memory peak including the cache.

### Choosing a target

- `native` chooses the system executable format. Eligible programs use direct ELF on Linux x86-64, PE on Windows x86-64 and Mach-O on macOS ARM64. `host` always uses the C toolchain.
- `elf`, `pe`, `macho`, `object` and `wasm` use direct encoders for a [bounded subset](docs/backends.md#direct-language-subset). The optimizer folds checked constants, prunes unreachable branches and keeps frequently read x86-64 and ARM64 values in registers.
- `rust` remains the default for the full runtime, including record/replay, clocks, tasks, HTTP and TLS.

Try [the same scoring function](examples/native/cup.kg) in WebAssembly or run it directly.

```sh
krygo build examples/native/cup.kg --target wasm
node examples/native/host.mjs cup.wasm
krygo run examples/native/main.kg --target native
```

The [backend guide](docs/backends.md) covers compiler selection, WebAssembly exports, `extern "C"`, generated headers and incremental builds. The [benchmark suite](benchmarks/README.md) compares Krygo with Kotlin/JVM, Rust, Python, Go and C++ on four checked workloads, including 100,000 UTF-8 lap records. See the [measurements and raw samples](benchmarks/results/README.md) for build time, process time, memory and output size.

## Parallel tasks and replay

Read files or call APIs in parallel and replay the batch offline. A single failure can stop later batches. The package manager follows [transitive dependencies](docs/projects.md#transitive-dependencies), the [HTTP server](docs/server.md#https) can use TLS 1.3, and **F12** in [VS Code](editors/vscode/README.md) follows imports to their declarations.

```rust
import std::fs
import std::task

fn read_score(name: String) -> Result<String, String> uses FileRead {
    return Ok(trim(fs::read(name)?))
}

fn main() uses Console, FileRead {
    match task::try_map(["blue.txt", "red.txt"], 2, read_score) {
        Ok(scores) => {
            for score in scores { print(score) }
        }
        Err(message) => { print(message) }
    }
}
```

Try the [complete example](examples/batch.kg) with two text files in the directory passed to `--allow-read`. [Record and replay it](docs/concurrency.md#batches-with-effects) after removing the files.

| Try it | What to look for |
| --- | --- |
| `krygo test examples/tasks.kg` | [Parallel tasks](docs/concurrency.md) with stable ordering and value isolation |
| `krygo run examples/server.kg --allow-listen 127.0.0.1:8080` | [Native HTTP](docs/server.md) with a health check and echo endpoint |
| [Install the scoring library](docs/projects.md#remote-git-packages) | Version ranges, a lockfile and verified offline builds |
| `krygo fmt --check examples` | [Formatting and JSON diagnostics](docs/tooling.md) for CLI and editor use |
| [Run the Vértice API](examples/vertice/README.md) | Record championship results with POST and read the profile with GET |

## Files and data

Krygo programs can read and write files, exchange JSON over HTTP and reuse the recorded results offline. The [standard library](docs/stdlib.md) also includes pure text and math functions. [Local packages](docs/projects.md) let modules share code without sharing all their names.

```rust
import std::fs
import std::json

fn load(path: String) -> Result<Json, String> uses FileRead {
    return json::parse(fs::read(path)?)
}

fn main() uses Console, FileRead {
    match load("profile.json") {
        Ok(doc) => { print(json::field(doc, "credits").is_some()) }
        Err(message) => { print(message) }
    }
}
```

A declaration like `uses FileRead` tells the compiler what a function can do. A runtime option like `--allow-read saves` selects the directory it may access. Recordings include the file contents, HTTP bodies and failures. A replay compares the arguments and reuses those results without reading the original files, writing data or sending requests.

## Language basics

[Typed collections and generics](docs/collections.md) make it possible to model real data. A checked lookup returns an option, and the compiler requires a match to cover every case.

```rust
fn first<T>(items: List<T>) -> Option<T> {
    return items[0]
}

fn main() uses Console {
    let podium = ["Maya", "Alex", "João"]
    match first(podium) {
        Some(name) => { print("Winner: {name}") }
        None => { print("No finishers") }
    }
}
```

Try [the collection example](examples/collections.kg) for records, ordered maps, enum payloads and recoverable errors. See the [changelog](CHANGELOG.md) for migration notes.

## Get started

Download the [latest published release](https://github.com/Personed/Krygo/releases/latest) for **Linux x86-64**, **Windows x86-64** or **macOS ARM64**. Check the ZIP against the release's `SHA256SUMS`, extract it and follow `INSTALL.txt`. Each ZIP also includes a checksum for its executable. Install the [VS Code extension](editors/vscode/README.md) from the accompanying VSIX.

To build the compiler from source, install Rust 1.80 or later, Cargo and a native linker. Cargo fetches the locked `sha2` dependency for Mach-O signing and check fingerprints. For a pre-release feature, build the matching checkout. [TLS builds](docs/server.md#https) additionally use Cargo, Rust 1.85+, a C toolchain and pinned rustls dependencies. The HTTP client uses system `curl`. Remote packages require Git. From the repository root, run

```sh
cargo fetch --locked
cargo install --path . --locked --offline
krygo run examples/hello.kg
krygo test examples/collections.kg
```

To try it without installing, use `cargo run --locked -- run examples/hello.kg`. Keep `rustc` on your path for the default backend.

### Run the Vértice championship

The [Vértice project](examples/vertice/README.md) calculates eight-driver standings, prevents duplicate rewards and saves an event journal. Its Krygo modules cover three calendars. Run the sample season from the repository root in a POSIX shell.

```sh
mkdir saves
krygo test examples/vertice
krygo run examples/vertice --allow-read saves --allow-write saves --record cup.ktr < examples/vertice/season.txt
krygo replay examples/vertice cup.ktr
```

The `save` command writes `saves/profile.json`. Start a new session with the same grants to resume. Use `examples/vertice/main.kg` for the original console-only journal. The sample player finishes first, second and first. The final table awards 68 points and 13,350 credits. See [the Portuguese guide](examples/vertice/README.md) for PowerShell instructions, interactive commands and resuming a season.

### Catch a regression

```sh
krygo run examples/session.kg --record first.ktr
krygo replay examples/session.kg first.ktr
```

Enter a name on the first run. Replay uses the saved name and clock reading. Change `Welcome` in the greeting to `Hello` and run the replay again. The command exits with an output mismatch at event 4, even if the timestamps on your machine have changed.

**Recordings contain the input and output in full.** Use sample data and keep the files private. A recording always needs a fresh filename.

### Start a project

```sh
krygo new hello
cd hello
krygo check
krygo test
krygo build
```

Run the resulting program with `./main` on Linux or macOS, or `.\main.exe` on Windows. The executable runs independently of the compiler on a compatible host.

| Command | What it does |
| --- | --- |
| `krygo new [--lib] DIR` | Creates a package and a test |
| `krygo init [DIR]`, `krygo info [DIR]` | Initializes or inspects a project |
| `krygo search [TERM]`, `krygo add NAME [--version RANGE]` | Finds and installs a catalog entry |
| `krygo tree [DIR] [--json]` | Lists the offline graph with Git pins |
| `krygo symbols [PATH] [--json] [--stdin]` | Indexes project declarations. Use [`--buffers`](docs/1.2.md#work-across-unsaved-modules) for unsaved imports. |
| `krygo bench [PATH] --samples N --report FILE` | Saves time samples, median, p95, MAD and executable size in a new JSON file |
| `krygo build PATH --target host --with-replay` | Builds a standalone C11 recorder |
| `krygo add NAME DIR`, `krygo remove NAME` | Manages local libraries in `krygo.toml` |
| `krygo add NAME --git URL [--rev REF] [--subdir DIR]` | Pins a remote library |
| `krygo fetch [--locked]`, `krygo update [NAME]` | Restores or updates remote packages |
| `krygo fmt [--check] [FILE]` | Formats a module or directory, or checks for differences |
| `krygo check [PATH] [--incremental DIR]` | Checks the root and its imported modules without invoking the backend |
| `krygo definition FILE LINE COLUMN [--stdin]` | Returns a declaration location as JSON |
| `krygo run [FILE] [OPTIONS]` | Runs with optional recording and [explicit grants](docs/stdlib.md) |
| `krygo replay FILE LOG [--target BACKEND]` | Replays inputs and checks outputs in order |
| `krygo trace inspect LOG`, `trace verify LOG`, `trace diff LEFT RIGHT` | [Inspect and compare recordings](docs/1.2.md) without executing a program |
| `krygo test [FILE]` | Runs the project's pure tests, stopping on the first failure |
| `krygo build [FILE] [--tls] [-o PATH]` | Creates an optimized executable at a new path |
| `--target rust`, `native`, `host`, `elf`, `wasm` | Select a backend for build, run or test |
| `krygo build FILE --target object --header FILE.h` | Emit a Linux x86-64 object and C declarations |
| `--incremental DIR` | Reuse code in a trusted local directory |

`FILE` can also be a project directory. The default is the current directory, using the manifest entry or `main.kg`. Build defaults to the file stem in your working directory. Choose a fresh output name to keep an older build.

## What works today

| Example | Language features |
| --- | --- |
| [Hello](examples/hello.kg) | Local type inference and string interpolation |
| [Podium](examples/podium.kg) | Value records, conditional returns and tests |
| [Fibonacci](examples/fibonacci.kg) | Mutable locals, range loops and checked arithmetic |
| [Session](examples/session.kg) | Console input, time and replay |
| [Collections](examples/collections.kg) | Arrays, lists, maps, generic records and exhaustive matching |
| [Data](examples/data.kg) | JSON, Unicode, math and strict input validation |
| [HTTP](examples/http.kg) | Origin grants, response handling and offline replay |
| [Vértice](examples/vertice/profile.kg) | Multi-file programs, persistent profiles, migration and recovery |

The bootstrap compiler has its own lexer, parser, type checker and effect checker. It produces a [typed intermediate representation](src/ir.rs). The [Rust emitter](src/emit.rs) embeds the [runtime](src/runtime.rs) and invokes `rustc` through the CLI. The [host emitter](src/backend/host.rs) sequences expressions and registers live values for the [Krygo heap](src/backend/host/values.h). The [direct backends](src/backend) lower checked scalar functions to slots and structured instructions, then encode them as ELF or Wasm.

Krygo supports one source per dependency name and reconciles compatible ranges for [Git packages](docs/projects.md#transitive-dependencies). See [1.0 compatibility](docs/compatibility.md) and the [roadmap](docs/roadmap.md).

## Contributing

See [the development guide](CONTRIBUTING.md) for the compiler layout and checks. The name combines **K**otlin, **R**ust, P**y**thon and **Go**.

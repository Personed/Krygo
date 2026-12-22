# Comparing Krygo with Kotlin, Rust, Python, Go and C++

The [1.3 candidate report](results/v1.3.0/final-check/README.md) compares clean builds, generated programs, replay and HTTP with 1.2.0 on Linux, Windows and macOS. It includes separate checks of Linux C11 telemetry and Windows Vértice latency. See the [scale protocol](scale.md) for the opt-in HTTP worker tests.

The [1.2 report](results/v1.2.0/README.md) compares the compiler, generated programs and Vértice with 1.1.0. The four-round API run exercises both versions at 1, 8, 32 and 128 clients. The 12-round confirmation repeats all four levels. The balanced Windows run and other language controls retain 1 and 8. The [separate connection reuse experiment](results/v1.2.0/keepalive.py) checks that a single HTTP/1.1 client keeps its socket.

[Published results and raw samples](results/README.md) · [Runner](run.py) · [Compiler CI](https://github.com/Personed/Krygo/actions/workflows/ci.yml)

The suite measures command-line programs from process creation to exit on Linux x86-64. Each implementation solves the same problem, prints one integer and exits. An incorrect answer, failed command or timeout stops the run. Timing differences never fail CI.

| Workload | Work performed by each program | Required stdout |
| --- | --- | ---: |
| [race](race) | Update a bounded pace and award points over 2,000,000 rounds | `3499903` |
| [fib](fib) | Calculate Fibonacci at 31 by recursion, without memoization | `1346269` |
| [primes](primes) | Count primes through 1,000,000 by trial division with odd candidates and odd divisors | `78498` |
| [laps](laps) | Read 100,000 UTF-8 records from stdin and sum São Paulo lap times below 90,000 ms | `937487363` |

The first three cases exercise Krygo's direct ELF (`native`), C11 (`host`), Wasm and default Rust backends. For `laps`, Krygo's `native` target selects C11 because the program reads and parses text. This case runs once with that backend and once with the default Rust backend. The [direct encoders](../docs/backends.md#direct-language-subset) cannot compile it. All four cases also run Kotlin/JVM, Rust, Python, Go and C++, giving **34 combinations**.

## Reproduce the comparison

Install stable Rust with Cargo, GCC and G++, Go, Python 3.12, Node.js, a JDK and `kotlinc` on the same Linux x86-64 host. The [CI workflow](../.github/workflows/ci.yml) uses JDK 21, Node.js 22 and the [Kotlin 2.5.0 compiler](https://github.com/JetBrains/kotlin/releases/tag/v2.5.0). Each report lists the exact tool versions used. The runner uses local tools and the Python standard library.

From a clean checkout, close other CPU-intensive jobs and run the following commands in the repository root.

```sh
cargo test --locked
cargo build --release --locked
target/release/krygo fmt --check benchmarks
python3 -m unittest discover -s benchmarks
python3 benchmarks/run.py --samples 9
```

For a quicker correctness check, use `python3 benchmarks/run.py --check-only` in the last step. It runs each applicable Krygo test and checks every implementation once without writing timings. A full run writes `target/benchmarks/summary.md` and `target/benchmarks/samples.json`. Choose a fresh directory with `--out` to keep earlier runs. CI uploads both files as `krygo-benchmarks-linux-x64`.

## Input and verification

- The [reference tests](test_run.py) recompute the expected answers, using iterative Fibonacci and a sieve for prime counting. The Krygo sources also contain small boundary tests run on each applicable backend before timing.
- For `laps`, the runner creates one regular file before timing. Its first line is the row count. Row `i`, starting at zero, contains `track,milliseconds` and a line feed. The track cycles through Monza, São Paulo, Suzuka and Spa. The time is `60000 + (i * 7919) % 60001`. Each invocation reads from the beginning of the same file. The JSON records its SHA-256 digest. File generation and opening are outside the timer. Reading, parsing and filtering are inside it.
- Every process, including each warm-up, must print the expected value. Inputs stay within signed 64-bit range. Krygo checks integer overflow, Python uses arbitrary precision, and other compiled programs use their ordinary optimized arithmetic.

## Reading the measurements

| Column | Definition |
| --- | --- |
| Build ms | Median wall time for three fresh outputs after a warm-up build. Includes compiler startup and linking or JAR packaging. Toolchain caches may be warm, particularly Go's build cache. Krygo's incremental cache is off. |
| Run ms | Median elapsed time measured by the [monotonic clock helper](measure.c) from before `fork` through `wait4`. The first full pass is discarded. Each pass rotates which program runs first. |
| MAD ms | Median absolute distance from the median run time. A small gap relative to this spread is weak evidence of a difference. |
| Peak KiB | Median per-process peak resident memory from `wait4`. A zero median means unavailable. This includes runtime memory and excludes compiler memory. |
| Output bytes | Size of the generated file. External runtimes and shared libraries are excluded. Python runs from source with bytecode caching disabled. |

Kotlin uses `kotlinc -include-runtime` and `java -jar`. Its JAR includes the Kotlin standard library. Each invocation starts a new JVM and includes any JIT compilation. Wasm likewise starts Node.js, validates and compiles the module. A warm-up process can populate filesystem caches but cannot warm the next process's JIT. The default Krygo backend initializes the Krygo runtime. Direct ELF includes its own small output routine.

These are end-to-end CLI measurements. They do not estimate steady-state JVM throughput, HTTP latency or server capacity. Compare the same workload on the same machine. Keep build, execution, memory and size separate.

## Compare two C11 builds

[1.1.0 candidate against 1.0.2](results/v1.1.0-perf/README.md) · [PR #14 against PR #13 and 1.0.1](results/pr-14/README.md) · [PR #13 compared with 1.0.1](results/pr-13/README.md) · [Krygo 1.0.1 compared with 1.0.0](results/v1.0.1/README.md) · [Krygo 1.0.0 compared with 0.9.2](results/v1.0/README.md) · [Rust, C11 and native builds compared with 0.9.1](results/builds-and-runtime/README.md) · [Incremental edits and compiler size since 0.9.0](results/incremental/README.md) · [Krygo 0.9.0 packages, editor and backend results](results/v0.9/README.md) · [Native execution after #6](results/native-runtime/README.md) · [Krygo 0.8.0 native and C11 results](results/v0.8/README.md) · [Builds, strings and GC](results/text-gc/README.md) · [Collection updates](results/collections/README.md) · [Results against 0.7.1](results/c11-builds/README.md) · [Earlier comparison with 0.7.0](results/c11/README.md) · [Comparison script](compare_host.py) · [Mixed UTF-8 workload](host/utf8.kg)

Use Git, Python 3.12, Cargo, stable Rust and a C compiler in a clean checkout. Choose GCC on Linux, Apple Clang on macOS or MinGW-w64 GCC on Windows. The Linux x86-64 diagnostics require a GNU-compatible linker with `--wrap`. Use `python` in place of `python3` on Windows.

```sh
cargo fetch --locked
git worktree add --detach ../krygo-092 v0.9.2
cargo fetch --locked --manifest-path ../krygo-092/Cargo.toml
python3 -X utf8 benchmarks/compare_host.py --with-rust --with-vertice --baseline ../krygo-092
```

The example uses [0.9.2](https://github.com/Personed/Krygo/releases/tag/v0.9.2) as the baseline. Choose another commit to change the baseline. The runner builds both compilers offline in release mode. For longer runs, append `--build-samples 12 --samples 60`.

For a standalone rerun of selected Rust programs, use `--rust-cases`. The command below writes one report and its raw samples directly under the output directory. Each compiler still runs the same source tests before timing. The sources and expected answers are identical to the full comparison.

```sh
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-092 --rust-cases fib map --samples 60 --out target/focused
```

### Check list processing and compiler builds

The 4,096-entry `inspect` and `list` cases can take less time than launching a process. The pull request workflow repeats those programs 120 times per compiler on a second runner for each platform. A separate 40-sample series uses 2,097,152 entries. Only the argument to `record` in the temporary source changes. The script computes both expected totals independently and checks every process. Keep the two lengths separate when interpreting changes.

For the PR #13 comparison, start at the repository root of a clean checkout of `e4c1538` and use v1.0.1 as the baseline. To reproduce the earlier [1.0.1 report](results/v1.0.1/README.md), use `c9a4cf7` as the candidate and `v1.0.0` in the worktree command, skipping the ten-program repeat. Each series alternates the order on the same machine and discards the warm-up. The last command measures the compiler itself, using a fresh Cargo output directory for each of four measured builds per revision.

```sh
git worktree add --detach ../krygo-101 v1.0.1
cargo fetch --locked
cargo fetch --locked --manifest-path ../krygo-101/Cargo.toml
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-101 --with-rust --with-vertice
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-101 --rust-cases inspect list --samples 120 --out target/focused/original
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-101 --large-lists --samples 40 --out target/focused/large
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-101 --rust-cases race primes gc list inspect fib map strings utf8 laps --build-samples 8 --samples 40 --out target/focused/repeat
python3 -X utf8 benchmarks/results/incremental/rebuild.py ../krygo-101 . > target/focused/rebuild.json
```

Download `krygo-lists-<OS>-<ARCH>` for both list lengths, the second run of all ten Rust programs and clean compiler timings. The [PR #13 report](results/pr-13/README.md) keeps the main run and the repeat separate. Most comparisons use the pull request base. Stacked PRs targeting `feat/1.1.0` compare against v1.0.2. The `stable/` directory contains two extra 40-pair comparisons against the pinned stable version (v1.0.1 in PR #14 and v1.0.2 for the 1.1 candidate). One runs the large lists. The other selects `--rust-cases race fib vertice` with the same championship input and expected transcript as `--with-vertice`. See [PR #14 measurements and commands](results/pr-14/README.md#reproduction). Full-process timings include startup at both lengths. A difference smaller than the spread between runs is weak evidence, particularly for the short cases.

### Additional comparisons

On pull requests a second Linux runner repeats Fibonacci and Map against the PR base. Both Linux runners also check them against the exact 0.9.1 commit from before the slowdown. The CPU model is captured in each report. Download `krygo-regressions-linux-x64` and the `reference/` folder of `krygo-benchmarks-linux-x64` for the additional samples.

Each compiler builds ten programs with `--target host`. The four cases above are joined by six additional workloads. The [reference tests](test_compare_host.py) independently calculate the collection, text and telemetry checksums.

| Workload | Operations | Required stdout |
| --- | --- | ---: |
| [utf8](host/utf8.kg) | Transform 100,000 labels with trimming, splitting on a four-byte separator, case conversion, joining and replacement | `1275000` |
| [list](host/list.kg) | Append 4,096 lap times, keep the original session, update each time and sum both versions | `737130486` |
| [map](host/map.kg) | Apply 16,384 awards to 1,024 drivers, preserve the standings, remove 256 entries and sum the original points and ID-weighted remaining scores | `81995244` |
| [strings](host/strings.kg) | Assemble and trim 80,000 multilingual race messages. Measure the feed and the new messages in Unicode scalar values and detect the finish flag | `6799862` |
| [inspect](host/inspect.kg) | Append 4,096 laps and pass the list into a function to read the most recent lap after each append | `368503818` |
| [gc](host/gc.kg) | Replace 250,000 telemetry records in a 128-entry window. Keep a snapshot every 4,096 updates and read sector times from both windows | `62040586285` |

With `--with-rust`, both compilers also build all ten programs with the default Rust backend. The runner checks the same answers, times the full build including rustc and linking, and writes `rust/summary.md` and `rust/samples.json` under the output directory. The separate C11 allocation counters do not apply to Rust.

With `--with-vertice`, a separate Rust report in `vertice/` measures the [Vértice terminal](../examples/vertice/main.kg). The [input generator](vertice.py) follows the [championship test](../tests/championship.rs) for 180 seasons and 720 races. Each run must match the full 0.9.1 transcript after normalizing CRLF to LF. This project uses the same six build and twenty execution samples per compiler and stays separate from the ten smaller programs.

The runner also compares `--target native` on `race`, `fib`, `primes` and [calls](calls/main.kg). The last case invokes a checked scoring helper 6,000,000 times and must print `54000021000000`. Both revisions in the example generate native machine code directly on Windows x86-64, macOS ARM64 and Linux x86-64. Revisions before #6 used C11 for native builds on Windows and macOS. Consider build cost, file size and execution separately.

The C11 cases include allocation, garbage collection and process startup. Lists grow incrementally. Driver IDs repeat, so most map writes replace an existing score. Random insertion into a large ordered map can still require moving a suffix of the table.

The runner discards the first build and the first execution of each program. Both sample counts must be even so that each version goes first equally often. Every build creates a fresh executable without Krygo's incremental cache. Build times include compiler startup and any C compilation and linking. The runner records the byte length and SHA-256 of each final executable outside the timed region. Identical hashes help distinguish runs of the same binary. Different hashes can also reflect build metadata. The separate `compiler_bytes` field records the sizes of the two Krygo CLIs.

By default, each version gets six builds and 20 process launches per case. The runner writes the C11 report and samples to `target/host-comparison` and the native report and samples to its `native/` subdirectory. Use `--out` to choose another directory. Linux uses [the timing helper](measure.c). On Windows and macOS the Python timer includes process creation, output capture and exit. Compare versions within one system.

On pull requests, CI compares the proposed merge with its base using `--with-rust --with-vertice`. Download `krygo-c11-Windows-X64`, `krygo-c11-macOS-ARM64` or the `c11/` directory inside `krygo-benchmarks-linux-x64`.

Linux x86-64 allocation measurements use a separate build with [GNU linker wrappers](host/allocations.c). The counters cover calls from the generated executable to `malloc`, `calloc` and `realloc`, including temporary buffers. They exclude calls made inside shared libraries. A resize counts its full requested size. The sum of all requested bytes over the run can greatly exceed the peak managed heap reported by `KRYGO_MEMORY_STATS`. Neither metric measures total process RSS.

The Linux diagnostics also request `KRYGO_GC_STATS=1`. The `reserved_peak` value is the maximum simultaneous size of active and cached objects, including their headers. The runner checks that cached blocks have been released at exit and that the reserved peak stays within 128 KiB of the active peak. The block reuse table uses the active peak for a baseline without a cache. Allocator calls, reused blocks and collection cycles answer different questions. A block can be reused many times across successive collections.

## Package and editor benchmarks

The paired runner also writes `tools/summary.md` and `tools/samples.json`. Use `--skip-tools` for backend-only comparisons. The [fixture](compare_tools.py) creates 24 local packages and 49 reachable modules with 2,329 declarations. With 0.9.0 or a newer version as the baseline both compilers run `info`, `tree`, `symbols` and `check`. The first run of each command is discarded. Paired runs alternate order. Times include process launch and output capture. The fixture digest and the sizes of both cold caches are recorded.

Each compiler gets a separate cache. The runner times a full check without caching, a cold cache and a warm check with no changes. It alternates identical edits for both compilers, changing the first or last transitive module, the unsaved entry buffer, two leaves at once or a public function name. It checks the expected module counts and requires an invalid transitive edit to fail before timing begins. Network latency and editor UI work are outside the measurement.

For a baseline without incremental checks the runner retains the [0.8.0 comparison](results/v0.9/README.md) format. The baseline runs a full check and only the candidate can run `symbols` and `tree`.

## Diagnosing loopback stalls

After the regular API comparison, macOS and Windows PR jobs run [a separate probe](api/phases.py).
It starts a fresh Vértice server for each of 18 rounds per label and rotates all six
orders three times. The control starts the same executable as the baseline. Each
workload gets 16 warm-up requests and 200 measured requests per round.
Each request uses a new connection. The client records setup through connect, sending
the request, waiting for and parsing headers, reading the body and cleanup. These are
client-side intervals. They include scheduling and cannot isolate server CPU time.
The 8 ms count describes long waits and does not change the regression detector.

```sh
python3 benchmarks/api/phases.py path/to/baseline path/to/candidate target/scenarios/phases
python3 benchmarks/api/phases.py --summarize target/scenarios/phases
python3 benchmarks/api/phases.py path/to/baseline path/to/candidate target/scenarios/control --matrix
python3 benchmarks/api/phases.py --matrix --summarize target/scenarios/control
```

The Windows artifact has `phases/` and `phases-8/` for `/health` at one and eight clients.
On macOS, `--matrix` exercises `/health` and `/profile` at 1, 8, 32 and 128 clients per
server. The two bursts use the regular runner's starting gate. This mode uses
`psutil` to sample server CPU time and Python's process clock for client CPU time
outside the wall timer. Both clocks include user and system time. Per-request p95
ends at the last body byte. Cleanup counts toward batch time.

The macOS matrix waits 30 seconds before its first launch and two seconds between
servers. This gives the OS time to reclaim socket buffers after bursts of fresh
connections. All three labels use the same pacing. The waits are outside timed
batches. A socket failure aborts the diagnostic.

Each directory under `control/` holds the three labels, server and payload digests,
execution order, elapsed times and all samples in nanoseconds. Compare the two
baseline series before attributing a stall to code. Concurrent requests overlap,
so their phase totals can exceed wall time.

## Share a run

Include the source commit, both generated files, CPU and operating system, whether the host was virtualized, and any non-default flags or resource limits. Check the metadata for local details before posting. Use a [GitHub issue](https://github.com/Personed/Krygo/issues) for results or a pull request for a reproducible change. To propose a faster implementation, preserve the input, algorithm and expected output, then show both versions on the same host.

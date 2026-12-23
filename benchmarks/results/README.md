# Krygo benchmark results

| Comparison | Workloads | Reports |
| --- | --- | --- |
| 1.4.0 candidate vs 1.3.0 | Paired compiler servers, native maps, lists, C11 memory, replay and HTTP with identical worker counts on Linux, Windows and macOS | [Results](v1.4.0/README.md) · [CSV](v1.4.0/comparison.csv) · [Verification](v1.4.0/verify.py) · [Sources](v1.4.0/sources.json) |
| 1.3.0 vs 1.2.0 | Checks up to 50,000 functions, direct lists, C11 heap, one million events and HTTP up to 512 clients on three systems | [Results](v1.3.0/final-check/README.md) · [CSV](v1.3.0/final-check/comparison.csv) · [Verification](v1.3.0/final_check.py) · [Previous run](v1.3.0/follow-up/README.md) · [First run](v1.3.0/README.md) · [HTTP follow-up](v1.3.0/http.md) |
| 1.2.0 vs 1.1.0 | Direct, C11, Rust, Vértice, compiler builds, incremental checks and HTTP at 1, 8, 32 and 128 clients | [Results](v1.2.0/README.md) · [CSV](v1.2.0/comparison.csv) · [Verification](v1.2.0/verify.py) |
| 1.1.0 optimized vs 1.0.2 | Four runs on three platforms, HTTP controls and a direct comparison with the previous PR revision | [Results](v1.1.0-perf/README.md) · [CSV](v1.1.0-perf/comparison.csv) · [Confirmations](v1.1.0-perf/confirmation/) |
| 1.1.0 first candidate vs 1.0.2 | Incremental edits, HTTP latency and throughput, Rust, C11, native code, compiler and cache sizes | [Three platforms](v1.1.0/README.md) · [CSV](v1.1.0/comparison.csv) |
| PR #14 vs PR #13 and 1.0.1 | Large lists, Vértice, Fibonacci and Race, with ten-program repeats and clean builds | [Three platforms](pr-14/README.md) · [CSV](pr-14/comparison.csv) |
| PR #13 vs 1.0.1 | Two runs of ten Rust programs, Vértice, list sizes, C11, native, project commands and clean builds | [Three platforms](pr-13/README.md) · [CSV](pr-13/comparison.csv) |
| 1.0.1 vs 1.0.0 | Compiler size, clean builds, project checks, Rust, C11, native, Vértice and repeated list measurements | [Three platforms and raw samples](v1.0.1/README.md) |
| 1.0.0 vs 0.9.2 | Rust, C11, direct native, Vértice, project tools and repeat Linux comparisons against 0.9.1 | [Three platforms and raw samples](v1.0/README.md) |
| Build and execution time since 0.9.1 | Ten Rust programs, ten C11 programs, four direct native programs and eleven CLI commands | [Three platforms, verification and raw samples](builds-and-runtime/README.md) |
| Incremental checks and compiler size since 0.9.0 | Transitive edits, unsaved buffers, compiler rebuilds, C11 and native programs | [Three platforms, diagnostics and raw samples](incremental/README.md) |
| Krygo 0.9.0 vs 0.8.0 | 24 packages, incremental checking, project symbols, ten C11 and four native cases | [Three systems, two baselines and raw samples](v0.9/README.md) |
| Native execution after #6 | Four scalar programs on Windows x86-64, macOS ARM64 and Linux x86-64 | [Paired timings, C11 controls and verification](native-runtime/README.md) |
| Krygo 0.8.0 after #5 and #4 | Direct Windows PE, macOS Mach-O and Linux ELF, function calls and C11 collections | [Two rounds on four hosts, raw samples and verification](v0.8/README.md) |
| C11 build times, UTF-8 and garbage collection | Nine paired programs including a race feed and telemetry with retained snapshots | [Measurements and allocation counts](text-gc/README.md) |
| C11 collection updates after 0.7.1 | Lap lists, ordered standings and five control programs | [Paired runs on four hosts](collections/README.md) |
| C11 build times and executable sizes against 0.7.1 | Numeric programs, lap records and Unicode labels | [Build and size measurements](c11-builds/README.md) |
| C11 execution and allocator calls against 0.7.0 | Scalar operations and UTF-8 handling | [Runtime measurements](c11/README.md) |

[Latest cross-language report](incremental/ci-suite/summary.md) · [Raw samples](incremental/ci-suite/samples.json) · [Run the benchmarks](../README.md)

## Krygo 0.7.0 benchmark results

[Source at dc966a4](https://github.com/Personed/Krygo/tree/dc966a48db54fa44bf60b7ad5ea0a96fcf33b7de/benchmarks) · [Method and reproduction](../README.md) · [CI run](https://github.com/Personed/Krygo/actions/runs/50502248492)

On 19 December 2026, two Linux x86-64 hosts ran the same four programs in 34 configurations. Each host recorded 306 process times and 90 build times. Every warm-up and measured execution returned the expected answer.

The tables show **median elapsed milliseconds per fresh process** over nine runs, including startup. Lower values mean shorter waits. Compare entries in the same column and on the same host. The full reports also show build time, median absolute deviation, peak resident memory, artifact size and compiler versions.

## What stood out

- **Counting primes.** On GitHub Actions, default Krygo and Rust finished within 0.024 ms of each other. That gap is smaller than the median absolute deviation for either program. Go took 77.668 ms.
- **Reading lap records.** On both hosts, default Krygo took about four times as long as Rust and about half the time of Python. Python was faster than Krygo's C11 backend on both hosts.
- **Building small programs.** On GitHub Actions the direct ELF backend built the three scalar programs in 1.23–1.32 ms each, producing files of 653–980 bytes. This advantage is specific to programs that fit the direct backend.
- **Host differences.** The C11 backend took 141.384 ms to count primes on GitHub Actions and 658.677 ms on the development VM. The CPUs, Linux kernels and C compilers differ. These runs cannot isolate the cause.

## GitHub Actions

AMD EPYC 7763 64-Core Processor · 4 available CPUs · kernel 7.0.0-1024-azure

[Full report](2026-12-19/actions/summary.md) · [Raw samples](2026-12-19/actions/samples.json)

| Tool | Race | Fibonacci | Primes | Laps |
| --- | ---: | ---: | ---: | ---: |
| Krygo native | 18.065 | 12.375 | 80.726 | 68.701 |
| Krygo rust (default) | 15.753 | 9.329 | 66.386 | 21.374 |
| Krygo host | 18.447 | 46.162 | 141.384 | — |
| Krygo wasm | 58.964 | 43.540 | 234.031 | — |
| Kotlin/JVM | 71.691 | 62.036 | 135.936 | 136.482 |
| Rust | 11.444 | 5.095 | 66.362 | 5.440 |
| Python | 254.083 | 164.714 | 2164.045 | 54.078 |
| Go | 13.540 | 8.859 | 77.668 | 7.021 |
| C++ | 12.551 | 3.092 | 76.362 | 6.819 |

## Development VM

AMD EPYC 9V45 96-Core Processor · 9 available CPUs · kernel 6.18.64

[Full report](2026-12-19/local/summary.md) · [Raw samples](2026-12-19/local/samples.json)

| Tool | Race | Fibonacci | Primes | Laps |
| --- | ---: | ---: | ---: | ---: |
| Krygo native | 16.373 | 8.146 | 66.291 | 32.931 |
| Krygo rust (default) | 17.083 | 5.797 | 54.425 | 13.565 |
| Krygo host | 31.124 | 38.283 | 658.677 | — |
| Krygo wasm | 74.467 | 50.293 | 188.170 | — |
| Kotlin/JVM | 49.754 | 46.860 | 105.563 | 84.161 |
| Rust | 8.978 | 3.612 | 57.167 | 3.381 |
| Python | 152.669 | 109.007 | 1200.672 | 26.989 |
| Go | 13.038 | 7.361 | 63.850 | 5.526 |
| C++ | 10.944 | 2.072 | 70.282 | 5.109 |

## Interpreting this run

- **Krygo rust** uses the default Krygo compiler path, including its runtime. **Rust** is a separate implementation written directly in Rust.
- **Krygo native** generates ELF directly for the three scalar workloads. For UTF-8 input it uses C11. The host row would repeat that measurement, and the Wasm encoder cannot compile this case.
- Each Kotlin invocation starts a JVM. Each Wasm invocation starts Node.js. A long-lived process can have different performance. The first complete pass for each workload was discarded. All reported times include startup.

## Correctness checks

The source revision passed 84 Cargo tests, including the Vértice championship checks, and five benchmark harness tests. The runner also executed the four embedded Krygo test cases across 14 applicable workload and backend pairs. [Linux](https://github.com/Personed/Krygo/actions/runs/50502248492/job/155827946834), [Windows](https://github.com/Personed/Krygo/actions/runs/50502248492/job/155827946935) and [macOS](https://github.com/Personed/Krygo/actions/runs/50502248492/job/155827946923) passed the compiler checks. These cover direct code generation, WebAssembly, managed memory, Git packages, HTTP, parallel requests, TLS and replay.

The Linux CI job also passed C linking and the address, leak and undefined behavior sanitizer checks. The development VM passed address and undefined behavior checks with leak detection disabled after LeakSanitizer reported a fatal error in that environment.

To [share another measurement](../README.md#share-a-run), keep both output files together and identify the host and commit.

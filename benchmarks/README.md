# Comparing Krygo with Kotlin, Rust, Python, Go and C++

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

## Share a run

Include the source commit, both generated files, CPU and operating system, whether the host was virtualized, and any non-default flags or resource limits. Check the metadata for local details before posting. Use a [GitHub issue](https://github.com/Personed/Krygo/issues) for results or a pull request for a reproducible change. To propose a faster implementation, preserve the input, algorithm and expected output, then show both versions on the same host.

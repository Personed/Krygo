# Building and running Krygo programs since 0.9.1

[PR #10](https://github.com/Personed/Krygo/pull/10) · [Baseline v0.9.1](https://github.com/Personed/Krygo/releases/tag/v0.9.1) · [Candidate 4d85861](https://github.com/Personed/Krygo/commit/4d858615ee1c5010b9be44ef375a11300bdb6c58) · [GitHub Actions run](https://github.com/Personed/Krygo/actions/runs/50545917875)

This archive captures the first implementation. [PR #10](https://github.com/Personed/Krygo/pull/10) reports the follow-up that borrows function arguments and measures the Vértice terminal separately. The final ARM64 encoder keeps the 0.9.1 loop layout after the timings below and a [second run](https://github.com/Personed/Krygo/actions/runs/50546792269) showed longer execution times for native `calls` and `primes` on macOS.

All ten programs built in less time with the default Rust backend on every runner. The median reduction was **19.9% on Linux, 15.9% on Windows and 16.3% on macOS**. The largest execution gains came from replacing single elements in a list. Numeric workloads changed much less, and some took longer.

## Comparison by backend

For each program, divide the candidate median by the baseline median and subtract one. Each cell below is the median of those changes, giving every program equal weight. Negative values mean less time. Open a backend name for individual build times, executable sizes, process times and median absolute deviations. Each report has a sibling `samples.json`.

| Runner | Backend | Programs | Build time | Process time |
| --- | --- | ---: | ---: | ---: |
| Linux x86-64 | [Rust](linux/rust/summary.md) | 10 | -19.9% | -5.7% |
| Linux x86-64 | [C11](linux/host/summary.md) | 10 | 0.0% | 0.0% |
| Linux x86-64 | [Native](linux/native/summary.md) | 4 | -11.7% | -1.0% |
| Windows x86-64 | [Rust](windows/rust/summary.md) | 10 | -15.9% | -4.9% |
| Windows x86-64 | [C11](windows/host/summary.md) | 10 | +0.1% | -0.1% |
| Windows x86-64 | [Native](windows/native/summary.md) | 4 | -10.8% | -0.8% |
| macOS ARM64 | [Rust](macos/rust/summary.md) | 10 | -16.3% | -1.9% |
| macOS ARM64 | [C11](macos/host/summary.md) | 10 | -1.2% | -0.6% |
| macOS ARM64 | [Native](macos/native/summary.md) | 4 | -11.6% | +0.7% |

## Default Rust backend

Each cell shows 0.9.1 → candidate in milliseconds per fresh process. All programs use the same sources and inputs on both compilers.

| Program | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| `race` | 12.756 → 13.235 (+3.8%) | 18.530 → 18.581 (+0.3%) | 17.180 → 18.252 (+6.2%) |
| `fib` | 5.275 → 5.231 (-0.8%) | 9.811 → 9.616 (-2.0%) | 9.553 → 9.428 (-1.3%) |
| `primes` | 50.093 → 50.002 (-0.2%) | 55.110 → 55.004 (-0.2%) | 34.808 → 34.163 (-1.9%) |
| `laps` | 11.961 → 10.768 (-10.0%) | 35.597 → 32.352 (-9.1%) | 33.909 → 33.244 (-2.0%) |
| `utf8` | 16.782 → 14.810 (-11.8%) | 93.771 → 86.397 (-7.9%) | 53.062 → 45.707 (-13.9%) |
| `list` | 3.336 → 0.706 (-78.8%) | 77.353 → 5.223 (-93.2%) | 7.937 → 3.380 (-57.4%) |
| `map` | 1.252 → 1.282 (+2.4%) | 5.537 → 5.529 (-0.2%) | 5.313 → 5.272 (-0.8%) |
| `strings` | 10.625 → 9.120 (-14.2%) | 37.263 → 30.664 (-17.7%) | 45.231 → 39.244 (-13.2%) |
| `gc` | 936.942 → 8.194 (-99.1%) | 2002.736 → 43.939 (-97.8%) | 1536.955 → 34.299 (-97.8%) |
| `inspect` | 1.251 → 1.234 (-1.4%) | 6.140 → 6.116 (-0.4%) | 4.518 → 4.464 (-1.2%) |

- The Rust backend now omits unimported file, JSON and HTTP code, including the server. These ten programs use none of those modules. A service that imports all three has less code to omit. Startup still validates file and network grants.
- The [telemetry program](../../host/gc.kg) replaces 250,000 records in a window of 128, keeping a snapshot every 4,096 updates. The compiler recognizes `window = set(window, index, sample).unwrap_or(window)`. It evaluates the index and sample once, then updates a valid slot in place. Earlier snapshots keep their values. The resulting 44.81× to 114.34× speedup is specific to this update pattern. The [lap list](../../host/list.kg) also benefits.
- Borrowed text arguments reduce copying. The [race feed](../../host/strings.kg) took 13.2% to 17.7% less time. The scalar race simulation took 0.3% to 6.2% longer. Small changes near the observed spread may vary between runs.

## Other results and costs

- Direct native builds avoid an extra temporary copy. With the guarded x86-64 division path and rotated loops, prime counting time fell 13.3% on Linux and 12.3% on Windows. The Linux executable gained 16 bytes. On macOS, the native `calls` and `primes` programs took 10.3% and 3.3% longer, while `race` and `fib` took less time.
- The C11 lap parser and splitter reduced execution time by 3.9% to 12.3% on `laps`. Compiling this case cost 3.1% to 5.2% more time. The largest C11 build increase was 10.0% on macOS for `race`. The Linux allocation checks finished with zero live managed bytes for all programs.
- The release compiler grew by 5,896 bytes on Linux and 5,120 bytes on Windows (about 0.5% each). Its size on macOS was unchanged. The 49-module project used 9,083 bytes of incremental check cache on both versions. See the eleven CLI commands on [Linux](linux/tools/summary.md), [Windows](windows/tools/summary.md) and [macOS](macos/tools/summary.md).

## Method and reproduction

The PR base was the tagged commit `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`. The candidate was the CI merge `bb15542136bef22b1ad8c91c83d2314a51d6ab30`, with the same Git tree as `4d85861`. Both compilers were built from source in release mode on each runner. Each pair alternated order. The first build and execution were discarded. Every measured build created a new output with incremental compilation disabled. Every execution had to return the expected answer.

There are six builds and twenty executions per version per case, for **864 builds and 2,880 process timings** across three systems. The 1,320 CLI command timings are separate. Build time measures the Krygo application build, including compiler startup and any external compiler and linker. Compiling Krygo itself is outside that interval. Process time includes startup and exit. Compare versions within a runner. These shared CI hosts and small programs do not predict the speed of every project.

Run these commands from the repository root with the [benchmark prerequisites](../../README.md#compare-two-c11-builds). Use `python` on Windows.

```sh
python3 -X utf8 benchmarks/results/builds-and-runtime/verify.py
git worktree add --detach ../krygo-091 v0.9.1
git worktree add --detach ../krygo-perf 4d858615ee1c5010b9be44ef375a11300bdb6c58
cargo fetch --locked --manifest-path ../krygo-091/Cargo.toml
cargo fetch --locked --manifest-path ../krygo-perf/Cargo.toml
python3 -X utf8 ../krygo-perf/benchmarks/compare_host.py --with-rust --baseline ../krygo-091
```

The verifier checks the recorded revisions, fixture hashes, expected results, sample counts, memory counters and tables. It does not rerun the programs. A separate [Linux replay test](replay.py) produced identical 8,192-event recordings, replayed both directions and matched errors on five malformed recordings. After the paired run, reproduce that check with both CLIs.

```sh
python3 -X utf8 benchmarks/results/builds-and-runtime/replay.py ../krygo-091/target/release/krygo ../krygo-perf/target/release/krygo
```

# Krygo 1.1.0 candidate compared with v1.0.2

[PR #16](https://github.com/Personed/Krygo/pull/16) · [CI run](https://github.com/Personed/Krygo/actions/runs/50678990671) · [All 630 comparisons](comparison.csv) · [Source manifest](sources.json) · [Verification](verify.py)

**A single edit in a large module took less time in 179 of 180 paired checks.** The median fell by 63.7% on Linux x86-64, 37.1% on Windows x86-64 and 30.9% on macOS ARM64. The compiler stores body digests and signatures to do this. The same project's cache grew from 9,083 to 237,892 bytes.

The gains depend on what changed. In the 24-package project, editing one leaf reduced check time by 41.2% on Linux, 24.1% on Windows and 24.4% on macOS. Creating a fresh cache took 15.5% longer on Linux. Renaming a public function took 21.0% longer on Linux and 18.4% longer on macOS.

Building the compiler itself from scratch took 38.7% to 56.7% longer. For the ten programs compiled with the default Rust backend, the median change in process time was within 1% of v1.0.2 in both runs on all three platforms.

Figures read from v1.0.2 to the 1.1.0 candidate. Percent changes use the ratio of the two medians. A negative time change means faster execution. The [CSV](comparison.csv) includes the median absolute deviation (MAD), observations per version, the number of strictly better pairs for timing and throughput, and a link path to each source. Each test compares versions on the same runner. Different suites may use different CPUs.

<!-- measurements -->

## Editing a large module

Median elapsed milliseconds per fresh CLI process. The edited module contains 1,936 of 2,304 scoring functions. Each version used its own incremental cache. The first two pairs were discarded before collecting 60 pairs.

| Platform | No cache | Unchanged | One function edited | Faster edits | Cache bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Linux](linux/edits.json) | 6.843 → 6.813 (-0.4%) | 1.029 → 0.996 (-3.2%) | 6.835 → 2.482 (-63.7%) | 59/60 | 9,083 → 237,892 |
| [Windows](windows/edits.json) | 28.045 → 25.264 (-9.9%) | 15.564 → 13.626 (-12.4%) | 29.157 → 18.330 (-37.1%) | 60/60 | 9,083 → 237,892 |
| [macOS](macos/edits.json) | 11.214 → 10.308 (-8.1%) | 6.012 → 5.024 (-16.4%) | 10.647 → 7.361 (-30.9%) | 60/60 | 9,083 → 237,892 |

The separate [Linux repeat](linux/local/edits.json) recorded 5.029 → 2.007 (-60.1%) ms for the same edit. It is excluded from the hosted totals.

## Checking a distributed project

Median milliseconds for 20 pairs on 24 packages with 96 helpers each. Cold creates a new cache. Edited and last change different leaf modules. Buffer changes the root in memory. Multiple changes both leaves. Interface renames an exported function.

| Command | [Linux](linux/tools/summary.md) | [Windows](windows/tools/summary.md) | [macOS](macos/tools/summary.md) |
| --- | ---: | ---: | ---: |
| `info` | 1.354 → 1.313 (-3.1%) | 7.313 → 7.236 (-1.1%) | 4.529 → 4.546 (+0.4%) |
| `check` | 9.805 → 9.660 (-1.5%) | 17.794 → 16.979 (-4.6%) | 10.122 → 9.016 (-10.9%) |
| `cold` | 10.369 → 11.975 (+15.5%) | 19.937 → 20.517 (+2.9%) | 12.256 → 13.324 (+8.7%) |
| `unchanged` | 1.945 → 1.796 (-7.7%) | 8.667 → 7.808 (-9.9%) | 6.481 → 5.814 (-10.3%) |
| `edited` | 6.216 → 3.656 (-41.2%) | 14.583 → 11.067 (-24.1%) | 9.962 → 7.527 (-24.4%) |
| `last` | 6.225 → 3.756 (-39.7%) | 14.843 → 11.237 (-24.3%) | 8.846 → 7.349 (-16.9%) |
| `buffer` | 6.389 → 5.440 (-14.9%) | 14.903 → 13.173 (-11.6%) | 8.632 → 7.387 (-14.4%) |
| `multiple` | 6.364 → 3.749 (-41.1%) | 15.089 → 11.159 (-26.0%) | 10.579 → 7.559 (-28.5%) |
| `interface` | 10.703 → 12.953 (+21.0%) | 20.806 → 21.011 (+1.0%) | 13.910 → 16.468 (+18.4%) |
| `symbols` | 9.582 → 9.398 (-1.9%) | 17.688 → 16.547 (-6.5%) | 10.451 → 9.137 (-12.6%) |
| `tree` | 1.207 → 1.170 (-3.1%) | 5.933 → 5.778 (-2.6%) | 4.194 → 4.192 (0.0%) |

## Compiler cost

Four clean offline release builds per version, after a warm-up. The cache column refers to the distributed project. The binary is the compiler itself.

| Platform | Clean build (s) | Compiler (KiB) | Cache (bytes) |
| --- | ---: | ---: | ---: |
| [Linux](linux/rebuild.json) | 10.06 → 15.49 (+54.1%) | 1,136.0 → 1,379.6 (+21.4%) | 9,083 → 289,412 |
| [Windows](windows/rebuild.json) | 21.49 → 33.66 (+56.7%) | 984.0 → 1,178.5 (+19.8%) | 9,083 → 289,412 |
| [macOS](macos/rebuild.json) | 12.26 → 17.01 (+38.7%) | 977.1 → 1,155.4 (+18.3%) | 9,083 → 289,412 |

## Generated programs

Each cell is the median of the per-program percentage changes for build time and process time, in that order. The two Rust runs used different runners. The first used 6 builds and 20 launches per program, the repeat used 8 and 40. C11 and direct native used 6 and 20.

| Platform | Rust (10) | Rust repeat (10) | C11 (10) | Direct native (4) |
| --- | ---: | ---: | ---: | ---: |
| Linux | [+0.2% / 0.0%](linux/rust/summary.md) | [-0.2% / 0.0%](linux/repeat/summary.md) | [0.0% / 0.0%](linux/host/summary.md) | [+2.2% / 0.0%](linux/native/summary.md) |
| Windows | [+0.5% / -0.2%](windows/rust/summary.md) | [-0.6% / -0.1%](windows/repeat/summary.md) | [+0.2% / -0.1%](windows/host/summary.md) | [+0.5% / -0.9%](windows/native/summary.md) |
| macOS | [-0.1% / -0.4%](macos/rust/summary.md) | [+4.8% / +0.6%](macos/repeat/summary.md) | [-1.2% / +0.7%](macos/host/summary.md) | [+1.8% / -0.1%](macos/native/summary.md) |

Selected Rust process times in milliseconds. Both list programs use 2,097,152 entries and 40 pairs. The Vértice CLI plays 180 seasons and 720 races. The last column is an independent 40-pair repeat of that championship.

| Platform | List update and sum | Inspect | Vértice (20) | Vértice (40) |
| --- | ---: | ---: | ---: | ---: |
| Linux | 3.719 → 3.719 (0.0%) | 1.573 → 1.563 (-0.6%) | 84.026 → 78.716 (-6.3%) | 64.189 → 64.361 (+0.3%) |
| Windows | 11.354 → 11.338 (-0.1%) | 8.660 → 8.538 (-1.4%) | 100.355 → 102.362 (+2.0%) | 146.348 → 146.061 (-0.2%) |
| macOS | 15.048 → 15.746 (+4.6%) | 8.130 → 7.736 (-4.8%) | 72.242 → 71.919 (-0.4%) | 88.159 → 86.322 (-2.1%) |

## Vértice HTTP

Four alternating rounds per version. Each row uses the median of four per-round metrics. Higher throughput is better. The latency columns are in milliseconds. These short, local HTTP runs are sensitive to scheduling.

| Platform | Route × clients | Requests/s | p50 | p95 | p99 |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Linux](linux/api.json) | `/health` × 1 | 6,222 → 6,588 (+5.9%) | 0.143 → 0.136 (-5.3%) | 0.174 → 0.161 (-7.4%) | 0.193 → 0.175 (-9.3%) |
| [Linux](linux/api.json) | `/health` × 8 | 4,343 → 4,342 (0.0%) | 1.694 → 1.700 (+0.3%) | 2.694 → 2.802 (+4.0%) | 3.105 → 3.381 (+8.9%) |
| [Linux](linux/api.json) | `/profile` × 1 | 3,632 → 3,723 (+2.5%) | 0.260 → 0.255 (-2.2%) | 0.295 → 0.305 (+3.4%) | 0.305 → 0.336 (+10.0%) |
| [Linux](linux/api.json) | `/profile` × 8 | 3,957 → 3,910 (-1.2%) | 1.844 → 1.898 (+2.9%) | 2.882 → 2.810 (-2.5%) | 3.324 → 3.244 (-2.4%) |
| [Windows](windows/api.json) | `/health` × 1 | 679 → 537 (-20.9%) | 0.473 → 0.484 (+2.3%) | 7.625 → 14.674 (+92.4%) | 16.061 → 20.457 (+27.4%) |
| [Windows](windows/api.json) | `/health` × 8 | 2,111 → 1,684 (-20.2%) | 3.171 → 3.188 (+0.5%) | 4.939 → 17.258 (+249.4%) | 13.651 → 24.761 (+81.4%) |
| [Windows](windows/api.json) | `/profile` × 1 | 456 → 428 (-6.2%) | 0.957 → 0.963 (+0.7%) | 14.146 → 15.334 (+8.4%) | 22.787 → 22.494 (-1.3%) |
| [Windows](windows/api.json) | `/profile` × 8 | 534 → 585 (+9.6%) | 15.631 → 15.037 (-3.8%) | 26.499 → 25.747 (-2.8%) | 26.726 → 26.769 (+0.2%) |
| [macOS](macos/api.json) | `/health` × 1 | 5,270 → 5,099 (-3.3%) | 0.173 → 0.175 (+1.5%) | 0.208 → 0.224 (+7.7%) | 0.230 → 0.260 (+13.2%) |
| [macOS](macos/api.json) | `/health` × 8 | 7,142 → 7,451 (+4.3%) | 1.021 → 0.997 (-2.3%) | 1.638 → 1.560 (-4.8%) | 2.028 → 1.888 (-6.9%) |
| [macOS](macos/api.json) | `/profile` × 1 | 2,992 → 2,974 (-0.6%) | 0.311 → 0.315 (+1.3%) | 0.375 → 0.388 (+3.7%) | 0.497 → 0.474 (-4.6%) |
| [macOS](macos/api.json) | `/profile` × 8 | 6,287 → 5,970 (-5.0%) | 1.188 → 1.183 (-0.4%) | 1.451 → 2.080 (+43.4%) | 1.527 → 2.130 (+39.5%) |

Time to the first successful health response includes startup. Allocation counts come from separate instrumented processes with 16 samples per route. RSS is measured after each eight-client profile round and includes the runtime.

| Platform | Startup (ms) | Health allocations | Profile allocations | Profile RSS (MiB) |
| --- | ---: | ---: | ---: | ---: |
| Linux | 1.007 → 0.987 (-2.0%) | 31 → 31 (0.0%) | 2,493 → 2,493 (0.0%) | 2.55 → 2.55 (-0.1%) |
| Windows | 19.945 → 11.927 (-40.2%) | 31 → 31 (0.0%) | 2,514 → 2,514 (0.0%) | 4.55 → 4.55 (0.0%) |
| macOS | 6.124 → 5.305 (-13.4%) | 31 → 31 (0.0%) | 2,493 → 2,493 (0.0%) | 2.34 → 2.31 (-1.0%) |

## Slowdown checks

The [CI detector](../../regressions.py) flags median time increases of at least 10% when at least 75% of pairs are slower. It covers program builds, executions, CLI timings and HTTP wall time and p95. Clean compiler builds and cache size are reported separately. This scan covers every paired suite in the archive, including the additional Linux runs. Short series can trigger a warning from noise. See the CSV for dispersion and pair counts.

- **Linux** `tools cold +15.5% (19/20 slower)`, `tools interface +21.0% (20/20 slower)`
- **Windows** `/health 1 client wall_ns +21.8% (4/4 slower)`, `/health 1 client p95_ns +92.4% (4/4 slower)`
- **macOS** `repeat list build_ns +25.0% (8/8 slower)`, `rust strings build_ns +17.5% (6/6 slower)`, `tools interface +18.4% (18/20 slower)`

<!-- /measurements -->

The macOS compiler timing warnings varied between runners. In the [first run](macos/rust/summary.md), building `strings` took 17.5% longer and `list` was flat. In the [repeat](macos/repeat/summary.md), `strings` took 8.3% less time and `list` took 25.0% longer. The two runs are kept separate.

## Correctness checks

A [seeded edit stream](check_edits.py) exercised visibility, transitive calls, changed signatures, malformed bodies, tests, effects and recovery after a failed check. For each state the Linux run compared a fresh v1.0.2 result, a fresh candidate result and two consecutive candidate checks with the same cache. All 1,600 invocations agreed within their groups, including the diagnostic code, file, location and message. Of the 400 states, 173 were valid and 227 returned diagnostics.

The [replay fixture](../builds-and-runtime/replay.py) matched 8,192 events in both directions and rejected five malformed recordings. The [workflow](https://github.com/Personed/Krygo/actions/runs/50678990671) also covers the packaged editor extension, loopback Git catalogs, HTTPS and the Vértice examples.

## Reading the HTTP results

The server is the [Vértice application](../../../examples/vertice/api.kg) on loopback. Each request opens a new connection. Each round uses 16 warm-up requests and 200 measured requests per route and concurrency. The client verifies the full response, including a profile with four journal entries and 13,350 credits. The percentile columns use nearest ranks within each round. Treat the four rounds as the independent units.

On Windows with one client, the health route triggered a slowdown warning in all four pairs. The baseline's per-round p95 ranged from 0.55 ms to 14.83 ms. The candidate's ranged from 11.11 ms to 15.66 ms. With eight clients, the median of the four p95 values rose from 4.94 to 17.26 ms but fewer than three of four pairs were slower. This run warrants a repeat before attributing the difference to compiler changes. The payload hashes agree across all hosts.

Rust, Go, Python and Node.js serve the same health payload as controls. Their raw samples are in each `api.json`. The paired CSV compares the two Krygo versions only. The separate [local Linux API run](linux/local/api.json) used `--skip-go` and is excluded from the hosted comparisons. All three CI runners included Go.

## Evidence and reproduction

The baseline is [`f2095de`](https://github.com/Personed/Krygo/commit/f2095de4580f72f5a2ef22f4431d3105113908b9). GitHub tested the proposed merge `88921cdf547d30236b995cf754df9736ecf1cd73` of [`1d6d55d`](https://github.com/Personed/Krygo/commit/1d6d55de63f6cee810cde73ef5f9b33fdafa84c2) into [PR #15](https://github.com/Personed/Krygo/pull/15). Both the proposed merge and the candidate have Git tree `1bc3c7330137a1e0e154909c0a38c5fc3b07a15b`. The subsequent report commit contains no compiler changes.

- [Linux](linux/build.json), [Windows](windows/build.json) and [macOS](macos/build.json) record the compiler digest and Rust toolchain on the independent build runner. The reproducibility job checks each digest against a second build on that platform and compares SPDX inventories.
- The [source manifest](sources.json) records GitHub artifact IDs, ZIP digests, member paths and SHA-256 digests after normalizing line endings to LF. The local Linux samples are marked separately. No results from an older candidate enter the comparisons.
- The main and repeat suites use separate hosted runners. The `stable/` programs and lists are additional 40-pair measurements on the focused runner. The archive also includes 120 pairs on small lists and the [second Linux Fibonacci and Map run](linux/fib-map/summary.md).
- Run `python3 -X utf8 benchmarks/results/v1.1.0/verify.py` from the repository root with Python 3.12. The verifier checks the source manifest, revisions, workloads, expected outputs, sample counts, HTTP percentiles, payload digests and published tables. Add `--write` to regenerate the tables and CSV.

To repeat the paired suites, use a clean checkout of the report commit on this branch with the same compiler sources as `1d6d55d`. Install the dependencies in the [workflow](../../../.github/workflows/ci.yml) and run the following in Bash. Use `.exe` on Windows. Results depend on host load and toolchain versions.

```sh
git worktree add --detach ../krygo-102 f2095de4580f72f5a2ef22f4431d3105113908b9
cargo build --locked --release
cargo build --locked --release --manifest-path ../krygo-102/Cargo.toml
python3 -m pip install psutil==7.1.3
old=../krygo-102/target/release/krygo
new=target/release/krygo
out=target/v1.1.0
python3 -X utf8 benchmarks/results/builds-and-runtime/replay.py "$old" "$new"
python3 -X utf8 benchmarks/results/v1.1.0/check_edits.py "$old" "$new"
python3 -X utf8 benchmarks/edits.py "$old" "$new" "$out/edits.json"
python3 -X utf8 benchmarks/api/run.py "$old" "$new" "$out/api.json"
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-102 --with-rust --with-vertice --out "$out/host"
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-102 --rust-cases race primes gc list inspect fib map strings utf8 laps --samples 40 --build-samples 8 --out "$out/repeat"
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-102 --rust-cases inspect list --samples 120 --out "$out/original"
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-102 --large-lists --samples 40 --out "$out/large"
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-102 --large-lists --samples 40 --out "$out/stable/large"
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-102 --rust-cases race fib vertice --samples 40 --out "$out/stable/programs"
python3 -X utf8 benchmarks/results/incremental/rebuild.py ../krygo-102 . > "$out/rebuild.json"
python3 -X utf8 benchmarks/regressions.py "$out"
```

For the Linux-only repeat, use `--rust-cases fib map --samples 60` on a separate runner. The single-version language comparison and the legacy 0.9.1 reference checks remain in the CI artifacts.

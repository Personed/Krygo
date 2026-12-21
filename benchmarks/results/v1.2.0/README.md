# Krygo 1.2.0 candidate vs 1.1.0

[PR #17](https://github.com/Personed/Krygo/pull/17) · [CI measurements](https://github.com/Personed/Krygo/actions/runs/50701903846) · [All tables](measurements.md) · [CSV](comparison.csv) · [Provenance](sources.json)

**C11 string processing was 14.2% to 16.7% faster on all three systems.** Execution time across the ten default Rust programs changed by +0.1% on Linux, +0.2% on Windows and +1.8% on macOS. The compiler shrank on Linux and Windows and grew on macOS.

The [tuning comparison](measurements.md#effect-of-the-last-compiler-changes) shows why standalone C11 recording uses `--with-replay`. Linking the recorder into every program increased build time by 64.7% on Linux, 301.0% on Windows and 29.9% on macOS relative to each runner's baseline. In the final comparison ordinary C11 builds changed by +2.2%, +1.3% and −0.4% respectively. The CLI selects tracing automatically for recording and playback.

## What changed

Percentages compare medians on the same runner. Negative changes mean fewer bytes or less time. Rows covering multiple programs use a geometric mean of the per-program ratios. Each platform is independent.

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Compiler size | -4.4% | -8.0% | +4.3% |
| Clean compiler build | +2.0% | +0.9% | -2.5% |
| Check after a single edit | +1.4% | 0.0% | -1.0% |
| Build ten programs with Rust | +2.5% | +2.5% | 0.0% |
| Run ten programs with Rust | +0.1% | +0.2% | +1.8% |
| Build ten programs with C11 | +2.2% | +1.3% | -0.4% |
| Run ten programs with C11 | -1.2% | -0.8% | -2.1% |
| String processing in C11 | -16.7% | -14.9% | -14.2% |
| Run four direct native programs | 0.0% | -0.3% | +2.5% |
| Vértice championship | +1.4% | -0.4% | +2.4% |

The Linux C11 string test fell from 13.886 to 11.563 ms. Its managed heap peaked at 50,750 bytes, down from 67,611. In the GC workload the peak fell from 165,568 to 125,264 bytes, at a cost of 602 collections instead of 386 and 3.9% longer execution. In the UTF-8 test the allocator call count rose from 1,058 to 5,481. The managed heap excludes temporary buffers and stacks. See [memory and allocation data](linux/host/summary.md) and the Linux RSS samples in the CSV.

## Vértice HTTP

The same service, request bodies and client run on both versions. Each request opens a fresh loopback connection. The table shows the median of four round-level p95 values in milliseconds. Each round has 200 requests per route and version. At 128 clients the first wave accounts for most of the requests, so these are short bursts.

| Route | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 128 clients | 32.239 → 32.946 (+2.2%) | 41.471 → 42.298 (+2.0%) | 43.290 → 36.770 (-15.1%) |
| /profile · 128 clients | 33.746 → 33.054 (-2.1%) | 59.188 → 61.458 (+3.8%) | 28.958 → 27.767 (-4.1%) |

The [full tables](measurements.md#http-p95-across-four-rounds) cover 1, 8, 32 and 128 clients. The 12-round confirmations use 1 and 8. Windows also has a balanced-order check and connection phase measurements with a second copy of the baseline. Across the three systems, both routes and the two Krygo versions the primary and confirmation runs include 96,000 requests, plus 19,200 from the Windows balanced run. The CSV keeps these series separate.

In a [separate local Linux experiment](measurements.md#local-linux-experiment-with-one-sequential-client), one sequential client requested persistent connections from all three servers. With `serve_keep_alive` the median p95 fell by 36.5% on `/health` and 26.2% on `/profile` relative to 1.1.0. The ordinary 1.2 server was 14.2% slower and 2.0% faster respectively in that experiment. The client checked socket identity for every request. These results apply to a single connection. The server handles one connection at a time.

## Slowdown signals

On Windows the four-round `/health` p95 with eight clients rose from 4.224 to 12.241 ms (+189.8%). The 12-round confirmation measured −7.2% and the balanced run −10.6%. The two copies of 1.1.0 also differed in the separate eight-client phase check (94.995 vs 81.485 ms wall time). The short-run spike did not repeat consistently. At one client, the confirmation still shows a 23.2% increase in wall time. See [all Windows controls](measurements.md#windows-loopback-checks).

On macOS the `/health` p95 at 32 clients rose 21.2% in four rounds. No 12-round check covered that concurrency. On the second Rust runner, `list` and `inspect` builds slowed by 10.1% and 16.0%. The main Rust suite measured −1.7% and −3.1% for those builds. These workloads merit another run before release.

Of the 795 reported measurements, 9 time series meet the slowdown rule. Linux has 0, Windows 3 and macOS 6. The rule requires a median increase of at least 10% with at least 75% of pairs slower. [Review every signal](measurements.md#slowdown-signals). Related metrics can reflect the same event. A green workflow verifies correctness and sample integrity. Performance warnings are advisory.

## How to reproduce

The comparison base is the release commit [`e4d6d22`](https://github.com/Personed/Krygo/commit/e4d6d2234defff1e7d7df68f0929e595ad69afde). The measured code is [`b7b1f56`](https://github.com/Personed/Krygo/commit/b7b1f56138079e7bb40ecd842704d2b844b912da) in GitHub's test merge `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`. The subsequent report commit changes documentation and evidence only. Earlier [tuning data](previous/) comes from [run 50701032674](https://github.com/Personed/Krygo/actions/runs/50701032674) and is excluded from the primary figures. The additional comparisons against 1.0.2 and 0.9.1 in the workflow are excluded.

[Linux](linux/) · [Windows](windows/) · [macOS](macos/) · [Runner commands](../../../.github/workflows/ci.yml)

- The compiler build uses four paired clean offline builds after warm-up. Two independent builds on each platform produced the same compiler hash. The host, direct, Rust and championship suites use six builds and twenty fresh processes per version. Each program checks its expected output. Rust repeats use eight builds and forty processes on a second runner.
- The large module contains 1,936 of 2,304 functions. Its edit series has 60 pairs. The original list cases use 120 pairs. The larger workload has 2,097,152 entries and 40 pairs. Startup time is included in process timings.
- The manifest identifies 22 GitHub archives from the two runs, their SHA-256 digests and selected files. Windows line endings are normalized to LF. Each report links to its raw samples, with medians, median absolute deviations, pair counts and units in the CSV.
- From the repository root, run `python3 -X utf8 benchmarks/results/v1.2.0/verify.py`. It verifies sample counts, platforms, commits, fixture answers, payloads, percentiles, build hashes and saved tables. Pass `--write` to regenerate the CSV and tables from the stored samples.
- Use the [API driver](../../api/run.py) with paths to both compilers and a new JSON file for a fresh run. For the local experiment run `python3 -X utf8 benchmarks/results/v1.2.0/keepalive.py OLD NEW result.json`. The [local observations](keepalive.json) use the 1.1.0 Linux release and the tested 1.2.0 Linux compiler with local Rust 1.100.0. Each route has 12 rounds with 16 warm-ups and 200 timed requests per mode. All six server orders occur twice.

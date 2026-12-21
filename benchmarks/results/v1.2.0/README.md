# Krygo 1.2.0 vs 1.1.0

[PR #17](https://github.com/Personed/Krygo/pull/17) · [Measured run](https://github.com/Personed/Krygo/actions/runs/50719001147) · [All tables](measurements.md) · [CSV](comparison.csv) · [Provenance](sources.json)

The [Windows and macOS retests](retest.md) cover the later socket changes through [dc339d4](https://github.com/Personed/Krygo/commit/dc339d4bc6fbe61a79794da950a576c7a42242a2). The tables below describe the original measured revision.

## macOS ARM64 follow-up

**None of the three original `/health` warnings returned** at eight and 32 clients in either ordinary series or the 18-round control. At 128 clients, wall time and p95 triggered warnings in four rounds for a third consecutive run. The longer series and the control measured much smaller differences. The table compares medians in milliseconds. Positive changes mean more time.

| macOS ARM64 · ms | 4 rounds | 12 rounds |
| --- | ---: | ---: |
| Health · 1 client · wall | 59.978 → 50.210 (-16.3%) | 71.450 → 70.408 (-1.5%) |
| Health · 8 clients · wall | 40.614 → 37.050 (-8.8%) | 49.101 → 44.320 (-9.7%) |
| Health · 32 clients · wall | 43.127 → 40.590 (-5.9%) | 46.786 → 47.756 (+2.1%) |
| Health · 32 clients · p95 | 9.893 → 9.726 (-1.7%) | 11.511 → 11.231 (-2.4%) |
| Health · 128 clients · wall | 44.156 → 52.168 (+18.1%) | 48.943 → 48.164 (-1.6%) |
| Health · 128 clients · p95 | 32.087 → 38.360 (+19.6%) | 33.707 → 31.922 (-5.3%) |
| Profile · 128 clients · wall | 54.383 → 47.936 (-11.9%) | 63.729 → 48.372 (-24.1%) |
| Profile · 128 clients · p95 | 32.954 → 27.839 (-15.5%) | 37.639 → 30.888 (-17.9%) |

The [first two runs](measurements.md#macos-concurrent-health-checks) flagged the same three `/health` timings. The [server](../../../src/runtime/server.rs) specializes the one-request loop, reuses bounded buffers and borrows the parsed request during routing. Header maps are empty at the start of every request. [Concurrent tests](../../../tests/server.py) check distinct and missing headers, duplicate rejection, oversized fields, connection close and replay.

Two later runs flagged [`/profile` with 128 clients](measurements.md#macos-profile-at-128-clients). Revision [21601d3](https://github.com/Personed/Krygo/commit/21601d333dbe2c2c6deed80878f99089195872c6) reduced copies in matches, text lookups and JSON decoding. Its four-round p95 fell 11.3%, but the new twelve-round confirmation measured a 22.2% increase with 9 of 12 pairs slower. [559f04d](https://github.com/Personed/Krygo/commit/559f04de1d0055baf12466f146aa233fad9d1739) then eliminated nested list copies in read-only loops and intermediate split lists. Loops that can change their own source still use a snapshot. The handler reads and validates the journal on every request.

The [follow-up to 559f04d](https://github.com/Personed/Krygo/actions/runs/50712991150) flagged `/health` at 32 clients in four rounds (+17.5% wall, +14.7% p95). The same metrics changed by −9.0% and +5.5% over twelve rounds. [5283264](https://github.com/Personed/Krygo/commit/528326489cb8374881c1fb5432921a5da5828f77) drains small request maps and reuses one cleared content-type entry after serializing a valid reply. Other headers stay out of that entry. The tests also cover outstanding replies, different MIME types and custom headers.

Separate instrumented builds counted 15 → 1 allocator calls per `/health` request on all three platforms. For `/profile` the counts were 1,932 → 1,192 on Linux, 1,953 → 1,213 on Windows and 1,932 → 1,192 on macOS. No instrumentation runs in the timed servers.

## macOS control experiment

The [first diagnostic](https://github.com/Personed/Krygo/actions/runs/50718533126/job/156505184865) exhausted socket buffers in the Python client after 30 complete server launches. Its four-round test flagged `/health` at 128 clients for wall time (+16.7%) and p95 (+20.3%) and `/profile` at one client for p95 (+10.3%). The twelve-round test had no warnings. The incomplete diagnostic is excluded.

The [completed experiment](measurements.md#macos-loopback-controls) ran after the two ordinary series. It waited 30 seconds before starting and two seconds between servers, outside the timers. Each of the six possible orders ran three times. The control relaunched the exact same 1.1.0 executable. The probe checked every response across 86,400 timed requests. [Raw samples](macos/control/) include client intervals and separate CPU times for the client and server.

At 128 clients on `/health`, the four-round series measured +18.1% wall time (4/4 slower) and +19.6% p95 (3/4 slower). In twelve rounds those changes were −1.6% and −5.3%. The previous [four-round series](previous/macos/7bf5870.json) and the [interrupted run](https://github.com/Personed/Krygo/actions/runs/50718533126/job/156505184865) flagged both metrics too.

In 18 balanced rounds the same workload measured +0.3% wall time and −3.5% p95 against the first baseline label. The two baseline launches differed by at least 10% in 13 of 18 pairs for each metric. None of the 16 candidate or 16 control timings met both warning thresholds.

For 200 requests at that load, median server CPU time was 3.946 ms and 4.445 ms for the two baseline labels and 3.816 ms for the candidate. Client CPU time was 81.233, 74.644 and 83.215 ms respectively. Mean setup through connect took 8.167, 7.717 and 9.242 ms per request. Waiting for and parsing headers took 12.934, 12.186 and 12.849 ms. The client and OS contribute substantial variation. The short-run warning remains unresolved.

| Workload | 1.1 vs 1.1 gap | 1.2 vs baseline | 1.2 vs control |
| --- | ---: | ---: | ---: |
| `/health` × 1 · wall | 14.6% | +0.4% | -0.1% |
| `/health` × 1 · p95 | 8.1% | -3.9% | -5.0% |
| `/health` × 8 · wall | 15.6% | +2.7% | +8.8% |
| `/health` × 8 · p95 | 23.2% | +9.5% | +9.2% |
| `/health` × 32 · wall | 9.5% | -2.1% | +0.6% |
| `/health` × 32 · p95 | 12.2% | -1.7% | +3.8% |
| `/health` × 128 · wall | 21.4% | +0.3% | +7.6% |
| `/health` × 128 · p95 | 23.2% | -3.5% | +7.0% |
| `/profile` × 1 · wall | 10.5% | -9.9% | -4.9% |
| `/profile` × 1 · p95 | 13.8% | -5.4% | -5.9% |
| `/profile` × 8 · wall | 20.4% | -4.7% | +1.1% |
| `/profile` × 8 · p95 | 14.2% | -9.3% | -1.0% |
| `/profile` × 32 · wall | 18.0% | -12.3% | -6.4% |
| `/profile` × 32 · p95 | 24.9% | -0.8% | +3.3% |
| `/profile` × 128 · wall | 19.6% | -19.3% | -12.5% |
| `/profile` × 128 · p95 | 20.0% | -15.1% | -8.7% |

The percentage gaps use the absolute difference between paired 1.1.0 times divided by their mean. Each row reports the median gap across 18 rounds. The remaining columns compare the 1.2.0 median with the corresponding median from each 1.1.0 label. A large gap shows variability between launches. It cannot rule out a change in server performance.

## Comparisons across platforms

| HTTP | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Health · 1 client · wall · 4 rounds | +2.6% | +28.1% | -16.3% |
| Health · 1 client · wall · 12 rounds | -0.5% | +24.4% | -1.5% |
| Health · 8 clients · wall · 4 rounds | -0.1% | +6.3% | -8.8% |
| Health · 8 clients · wall · 12 rounds | +0.1% | -2.1% | -9.7% |
| Health · 32 clients · wall · 4 rounds | -0.5% | -4.3% | -5.9% |
| Health · 32 clients · wall · 12 rounds | -0.6% | -2.7% | +2.1% |
| Health · 32 clients · p95 · 4 rounds | -3.9% | +0.6% | -1.7% |
| Health · 32 clients · p95 · 12 rounds | -1.5% | -4.1% | -2.4% |
| Health · 128 clients · wall · 4 rounds | +0.3% | -2.2% | +18.1% |
| Health · 128 clients · wall · 12 rounds | +0.6% | -1.2% | -1.6% |
| Health · 128 clients · p95 · 4 rounds | +1.6% | -5.0% | +19.6% |
| Health · 128 clients · p95 · 12 rounds | -1.3% | +3.1% | -5.3% |
| Profile · 128 clients · wall · 4 rounds | -0.9% | -9.1% | -11.9% |
| Profile · 128 clients · wall · 12 rounds | +0.9% | -2.4% | -24.1% |
| Profile · 128 clients · p95 · 4 rounds | -0.6% | -8.9% | -15.5% |
| Profile · 128 clients · p95 · 12 rounds | -0.4% | -0.7% | -17.9% |

| Rust build of race · ms | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| 6 builds per compiler | 323.505 → 323.950 (+0.1%) | 511.912 → 519.796 (+1.5%) | 720.211 → 720.963 (+0.1%) |
| 8 builds on a second runner | 253.701 → 256.832 (+1.2%) | 498.798 → 488.933 (-2.0%) | 559.909 → 567.349 (+1.3%) |

The [earlier macOS compilation warning](measurements.md#macos-rust-build-of-race) was +11.0% with 5 of 6 builds slower. The second runner measured +4.3%. The generated runtime now keeps the replay location with its own effect trace. Times include Rust generation, compilation and linking.

## Other timing signals

The [slowdown table](measurements.md#slowdown-signals) lists all 7 warnings among 879 comparisons. Linux had 0, Windows 1 and macOS 6. A warning requires both a median increase of at least 10% and slower results in at least 75% of paired observations. This rule applies to builds, processes, HTTP batch times and HTTP p95. Related warnings can come from the same batch.

- On Windows, single-client `/health` wall time rose 28.1% in four rounds and 24.4% in twelve. The first series had 3/4 slower pairs and the second 8/12. The balanced-order test measured −5.1%. The short series also warned in the [last completed comparison](https://github.com/Personed/Krygo/actions/runs/50715044183).
- On macOS, C11 builds of `race`, `laps` and `inspect` took 14.6%, 10.2% and 12.5% longer respectively. The Rust build of `utf8` took 12.0% longer on one runner and 5.0% longer on another. The two short `/health` warnings at 128 clients are detailed above.

## Compiler and generated programs

Each multi-program row uses the geometric mean of the per-program median ratios. Each program in the suite carries the same weight.

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Compiler size | -4.2% | -7.7% | +5.7% |
| Clean compiler build | +1.8% | +2.3% | +4.1% |
| Check after a single edit | -0.2% | -0.6% | -2.0% |
| Build ten programs with Rust | +1.4% | +0.5% | +1.3% |
| Run ten programs with Rust | -0.5% | -0.4% | -1.9% |
| Build ten programs with C11 | +2.1% | +1.5% | +6.8% |
| Run ten programs with C11 | -0.9% | -1.1% | -1.7% |
| C11 string processing | -19.3% | -14.8% | -16.3% |
| Run four direct native programs | -0.1% | -0.2% | -2.5% |
| Vértice championship | -5.4% | -10.1% | -10.4% |

## HTTP methodology

Both alternating series use the same clients at 1, 8, 32 and 128 concurrent connections. The short run takes four rounds and the confirmation takes twelve. At 32 and 128 clients a barrier starts the first wave together. Wall time covers 200 requests per round on fresh loopback connections. P95 is the 190th request time in ascending order. The table reports the median of these round percentiles. At 128 clients the first wave makes up most of a round.

The [Windows controls](measurements.md#windows-loopback-checks) include a balanced twelve-round series at 1 and 8 clients and separate phase tests with a second copy of 1.1.0. The primary, confirmation and balanced series contain 172,800 timed Krygo requests. This excludes warm-ups, language controls, phase tests and earlier revisions.

## Reproduce the measurements

The comparison base is [v1.1.0](https://github.com/Personed/Krygo/commit/e4d6d2234defff1e7d7df68f0929e595ad69afde). The [measured revision](https://github.com/Personed/Krygo/commit/c7630f3c66c2bbbb6e72d062b84919f17861df97) was tested as merge `bbdb8f92473af16cb504921fd180e58813efac0f`. Both have the same Git tree. Independent builds matched byte for byte on each platform. The [earlier report](https://github.com/Personed/Krygo/blob/7bf5870fe8ef6bb0cdb626b0d63cd84a1a5c126e/benchmarks/results/v1.2.0/README.md) remains available.

[Linux](linux/) · [Windows](windows/) · [macOS](macos/) · [Runner commands](../../../.github/workflows/ci.yml)

- Run `python3 -X utf8 benchmarks/results/v1.2.0/verify.py` from the repository root. It checks sample counts, platforms, revisions, workload answers, payloads, percentiles, compiler hashes and saved tables. Use `--write` to regenerate the CSV and tables.
- [sources.json](sources.json) identifies 46 Actions archives from twelve runs with their SHA-256 digests, member paths and individual file hashes. Windows line endings are normalized to LF. The [earlier tuning and HTTP results](previous/) are excluded from the current CSV. Each row records medians, median absolute deviations, sample count, units, faster pairs where applicable and the raw sample path.
- The compiler comparison uses four paired clean offline builds after warm-up. The C11, direct, Rust and championship suites use six builds and twenty fresh processes per version. Rust repeats use eight builds and forty processes on a second runner. Each benchmark checks its expected output.
- The large module contains 1,936 of 2,304 functions. Its edit series has 60 pairs. The original list cases use 120 pairs. The larger workload has 2,097,152 entries and 40 pairs. Startup is included in process timings.
- Use [the API driver](../../api/run.py) with paths to both compilers and a new JSON file. Use its default settings for the primary series and `--rounds 12` for confirmation. The [regression check](../../regressions.py) now checks every measured Krygo concurrency level.
- To repeat the macOS probe, run `python3 -X utf8 benchmarks/api/phases.py OLD NEW target/scenarios/control --matrix` with Python 3.12 and psutil 7.1.3. Read a saved probe with `python3 benchmarks/api/phases.py --summarize --matrix benchmarks/results/v1.2.0/macos/control`.
- A [separate local Linux experiment](measurements.md#local-linux-experiment-with-one-sequential-client) verified socket identity for each request with the 1.1.0 release, the measured Linux compiler and Rust 1.100.1. With one sequential client, persistent connections changed median p95 by -41.2% on `/health` and -37.2% on `/profile` relative to 1.1.0. These figures describe connection reuse only. Run `python3 -X utf8 benchmarks/results/v1.2.0/keepalive.py OLD NEW result.json` to repeat the experiment.

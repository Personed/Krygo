# Krygo 1.2.0 vs 1.1.0

[PR #17](https://github.com/Personed/Krygo/pull/17) · [Measured run](https://github.com/Personed/Krygo/actions/runs/50713689216) · [All tables](measurements.md) · [CSV](comparison.csv) · [Provenance](sources.json)

## macOS ARM64 follow-up

**The two test lengths give different results.** None of the three original `/health` measurements triggered the paired warning in this run. At 32 clients, wall time and p95 fell in four rounds but increased by more than 20% in twelve. Both were slower in 8 of 12 pairs, one short of the warning threshold. The 128-client `/profile` p95 triggered a warning in four rounds (+20.6%, all four pairs slower) and increased by 0.9% in the confirmation (5 of 12 slower). The table compares medians in milliseconds. Positive changes mean more time.

| macOS ARM64 · ms | 4 rounds | 12 rounds |
| --- | ---: | ---: |
| Health · 8 clients · wall | 51.021 → 47.944 (-6.0%) | 45.137 → 45.392 (+0.6%) |
| Health · 32 clients · wall | 47.654 → 38.866 (-18.4%) | 44.128 → 54.582 (+23.7%) |
| Health · 32 clients · p95 | 11.089 → 9.586 (-13.6%) | 11.127 → 13.567 (+21.9%) |
| Profile · 128 clients · wall | 57.274 → 60.108 (+4.9%) | 61.758 → 61.656 (-0.2%) |
| Profile · 128 clients · p95 | 33.986 → 40.999 (+20.6%) | 38.070 → 38.424 (+0.9%) |

The [first two runs](measurements.md#macos-concurrent-health-checks) flagged the same three `/health` timings. The [server](../../../src/runtime/server.rs) specializes the one-request loop, reuses bounded buffers and borrows the parsed request during routing. Each request gets a fresh header map. [Concurrent tests](../../../tests/server.py) check distinct and missing headers, duplicate rejection, oversized fields, connection close and replay.

Two later runs flagged [`/profile` with 128 clients](measurements.md#macos-profile-at-128-clients). Revision [21601d3](https://github.com/Personed/Krygo/commit/21601d333dbe2c2c6deed80878f99089195872c6) reduced copies in matches, text lookups and JSON decoding. Its four-round p95 fell 11.3%, but the new twelve-round confirmation measured a 22.2% increase with 9 of 12 pairs slower. [559f04d](https://github.com/Personed/Krygo/commit/559f04de1d0055baf12466f146aa233fad9d1739) then eliminated nested list copies in read-only loops and intermediate split lists. Loops that can change their own source still use a snapshot. The handler reads and validates the journal on every request.

The [follow-up to 559f04d](https://github.com/Personed/Krygo/actions/runs/50712991150) flagged `/health` at 32 clients in four rounds (+17.5% wall, +14.7% p95). The same metrics changed by −9.0% and +5.5% over twelve rounds. [5283264](https://github.com/Personed/Krygo/commit/528326489cb8374881c1fb5432921a5da5828f77) drains small request maps and reuses one cleared content-type entry after serializing a valid reply. Other headers stay out of that entry. The tests also cover outstanding replies, different MIME types and custom headers.

Separate instrumented builds counted 15 → 1 allocator calls per `/health` request on all three platforms. For `/profile` the counts were 1,932 → 1,192 on Linux, 1,953 → 1,213 on Windows and 1,932 → 1,192 on macOS. No instrumentation runs in the timed servers.

## Comparisons across platforms

| HTTP | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Health · 8 clients · wall · 4 rounds | -0.1% | +4.8% | -6.0% |
| Health · 8 clients · wall · 12 rounds | +0.4% | +7.9% | +0.6% |
| Health · 32 clients · wall · 4 rounds | -1.4% | 0.0% | -18.4% |
| Health · 32 clients · wall · 12 rounds | -0.1% | -7.7% | +23.7% |
| Health · 32 clients · p95 · 4 rounds | +2.3% | -1.9% | -13.6% |
| Health · 32 clients · p95 · 12 rounds | -2.8% | -2.9% | +21.9% |
| Profile · 128 clients · wall · 4 rounds | 0.0% | -6.8% | +4.9% |
| Profile · 128 clients · wall · 12 rounds | -0.4% | -6.6% | -0.2% |
| Profile · 128 clients · p95 · 4 rounds | +2.0% | -4.8% | +20.6% |
| Profile · 128 clients · p95 · 12 rounds | -2.7% | -2.2% | +0.9% |

| Rust build of race · ms | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| 6 builds per compiler | 317.480 → 323.765 (+2.0%) | 429.029 → 436.547 (+1.8%) | 504.831 → 513.315 (+1.7%) |
| 8 builds on a second runner | 334.296 → 337.668 (+1.0%) | 609.478 → 613.909 (+0.7%) | 663.860 → 625.350 (-5.8%) |

The [earlier macOS compilation warning](measurements.md#macos-rust-build-of-race) was +11.0% with 5 of 6 builds slower. The second runner measured +4.3%. The generated runtime now keeps the replay location with its own effect trace. Times include Rust generation, compilation and linking.

## Other timing signals

The [slowdown table](measurements.md#slowdown-signals) lists all 12 warnings among 879 comparisons. Linux had 0, Windows 1 and macOS 11. A warning requires both a median increase of at least 10% and slower results in at least 75% of paired observations. This rule applies to builds, processes, HTTP batch times and HTTP p95. Related warnings can come from the same batch.

- On macOS a single client on `/health` triggered both the wall and p95 warnings in both series. Wall time increased 30.7% in four rounds and 10.0% in twelve. P95 increased 29.5% and 16.0%, respectively. At eight clients, `/profile` wall time and p95 rose 15.9% and 25.9% in four rounds and fell 2.3% and 2.0% in twelve.
- The macOS Rust build of `map` rose 11.7% on one runner and fell 3.6% on the other. C11 `primes` and direct `fib` took 13.9% and 18.5% longer to build. The `check` command took 9.348 ms versus 8.407 ms.
- On Windows, clean compiler builds took 19.9% longer in the four-pair comparison. No Linux measurement met both thresholds.

## Compiler and generated programs

Each multi-program row uses the geometric mean of the per-program median ratios. Each program in the suite carries the same weight.

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Compiler size | -4.2% | -7.7% | +5.7% |
| Clean compiler build | +4.6% | +19.9% | -0.1% |
| Check after a single edit | -1.5% | +0.3% | -7.8% |
| Build ten programs with Rust | +1.2% | +1.2% | +1.5% |
| Run ten programs with Rust | -0.2% | +0.1% | -0.4% |
| Build ten programs with C11 | +2.1% | +1.8% | +3.9% |
| Run ten programs with C11 | -0.9% | -1.3% | +2.4% |
| C11 string processing | -18.6% | -11.3% | -13.1% |
| Run four direct native programs | 0.0% | -0.1% | -0.3% |
| Vértice championship | -11.1% | -11.4% | -9.6% |

## HTTP methodology

Both alternating series use the same clients at 1, 8, 32 and 128 concurrent connections. The short run takes four rounds and the confirmation takes twelve. At 32 and 128 clients a barrier starts the first wave together. Wall time covers 200 requests per round on fresh loopback connections. P95 is the 190th request time in ascending order. The table reports the median of these round percentiles. At 128 clients the first wave makes up most of a round.

The [Windows controls](measurements.md#windows-loopback-checks) include a balanced twelve-round series at 1 and 8 clients and separate phase tests with a second copy of 1.1.0. The primary, confirmation and balanced series contain 172,800 timed Krygo requests. This excludes warm-ups, language controls, phase tests and earlier revisions.

## Reproduce the measurements

The comparison base is [v1.1.0](https://github.com/Personed/Krygo/commit/e4d6d2234defff1e7d7df68f0929e595ad69afde). The [measured revision](https://github.com/Personed/Krygo/commit/528326489cb8374881c1fb5432921a5da5828f77) was tested as merge `569470c5fb6be18406726319ec0a7e364ebe163c`. Both have the same Git tree. Independent builds matched byte for byte on each platform. The [earlier report](https://github.com/Personed/Krygo/blob/c1f46c25ca4e26ff2419f335f2e8ac72eeeba67b/benchmarks/results/v1.2.0/README.md) remains available.

[Linux](linux/) · [Windows](windows/) · [macOS](macos/) · [Runner commands](../../../.github/workflows/ci.yml)

- Run `python3 -X utf8 benchmarks/results/v1.2.0/verify.py` from the repository root. It checks sample counts, platforms, revisions, workload answers, payloads, percentiles, compiler hashes and saved tables. Use `--write` to regenerate the CSV and tables.
- [sources.json](sources.json) identifies 40 Actions archives from ten runs with their SHA-256 digests, member paths and individual file hashes. Windows line endings are normalized to LF. The [earlier tuning and HTTP results](previous/) are excluded from the current CSV. Each row records medians, median absolute deviations, sample count, units, faster pairs where applicable and the raw sample path.
- The compiler comparison uses four paired clean offline builds after warm-up. The C11, direct, Rust and championship suites use six builds and twenty fresh processes per version. Rust repeats use eight builds and forty processes on a second runner. Each benchmark checks its expected output.
- The large module contains 1,936 of 2,304 functions. Its edit series has 60 pairs. The original list cases use 120 pairs. The larger workload has 2,097,152 entries and 40 pairs. Startup is included in process timings.
- Use [the API driver](../../api/run.py) with paths to both compilers and a new JSON file. Use its default settings for the primary series and `--rounds 12` for confirmation. The [regression check](../../regressions.py) now checks every measured Krygo concurrency level.
- A [separate local Linux experiment](measurements.md#local-linux-experiment-with-one-sequential-client) verified socket identity for each request with the 1.1.0 release, the measured Linux compiler and Rust 1.100.1. With one sequential client, persistent connections changed median p95 by -41.2% on `/health` and -37.2% on `/profile` relative to 1.1.0. These figures describe connection reuse only. Run `python3 -X utf8 benchmarks/results/v1.2.0/keepalive.py OLD NEW result.json` to repeat the experiment.

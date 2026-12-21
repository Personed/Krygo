# Krygo 1.2.0 vs 1.1.0

[PR #17](https://github.com/Personed/Krygo/pull/17) · [Measured run](https://github.com/Personed/Krygo/actions/runs/50711694653) · [All tables](measurements.md) · [CSV](comparison.csv) · [Provenance](sources.json)

## macOS ARM64 follow-up

**All five HTTP timings under investigation stayed below the warning criteria in both series.** The Rust build of `race` also stayed below them on two independent runners. The table compares medians in milliseconds. Positive changes mean more time.

| macOS ARM64 · ms | 4 rounds | 12 rounds |
| --- | ---: | ---: |
| Health · 8 clients · wall | 54.680 → 51.259 (-6.3%) | 45.338 → 49.024 (+8.1%) |
| Health · 32 clients · wall | 48.778 → 47.286 (-3.1%) | 46.605 → 48.012 (+3.0%) |
| Health · 32 clients · p95 | 11.586 → 11.988 (+3.5%) | 11.070 → 11.771 (+6.3%) |
| Profile · 128 clients · wall | 60.135 → 64.115 (+6.6%) | 62.891 → 65.724 (+4.5%) |
| Profile · 128 clients · p95 | 34.615 → 34.946 (+1.0%) | 38.216 → 39.003 (+2.1%) |

The [first two runs](measurements.md#macos-concurrent-health-checks) flagged the same three `/health` timings. The [server](../../../src/runtime/server.rs) specializes the one-request loop, reuses bounded buffers and borrows the parsed request during routing. Each request gets a fresh header map. [Concurrent tests](../../../tests/server.py) check distinct and missing headers, duplicate rejection, oversized fields, connection close and replay.

Two later runs flagged [`/profile` with 128 clients](measurements.md#macos-profile-at-128-clients). Revision [21601d3](https://github.com/Personed/Krygo/commit/21601d333dbe2c2c6deed80878f99089195872c6) reduced copies in matches, text lookups and JSON decoding. Its four-round p95 fell 11.3%, but the new twelve-round confirmation measured a 22.2% increase with 9 of 12 pairs slower. [559f04d](https://github.com/Personed/Krygo/commit/559f04de1d0055baf12466f146aa233fad9d1739) then eliminated nested list copies in read-only loops and intermediate split lists. Loops that can change their own source still use a snapshot. The handler reads and validates the journal on every request.

Separate instrumented builds counted 15 → 5 allocator calls per `/health` request on all three platforms. For `/profile` the counts were 1,932 → 1,196 on Linux, 1,953 → 1,217 on Windows and 1,932 → 1,196 on macOS. No instrumentation runs in the timed servers.

## Comparisons across platforms

| HTTP | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Health · 8 clients · wall · 4 rounds | -0.6% | +0.8% | -6.3% |
| Health · 8 clients · wall · 12 rounds | +1.9% | -6.9% | +8.1% |
| Health · 32 clients · wall · 4 rounds | +0.5% | +0.5% | -3.1% |
| Health · 32 clients · wall · 12 rounds | +1.8% | -2.3% | +3.0% |
| Health · 32 clients · p95 · 4 rounds | +1.3% | +2.6% | +3.5% |
| Health · 32 clients · p95 · 12 rounds | +1.4% | -2.8% | +6.3% |
| Profile · 128 clients · wall · 4 rounds | -2.7% | -2.3% | +6.6% |
| Profile · 128 clients · wall · 12 rounds | -6.2% | -2.1% | +4.5% |
| Profile · 128 clients · p95 · 4 rounds | +1.7% | -3.7% | +1.0% |
| Profile · 128 clients · p95 · 12 rounds | +1.6% | -3.9% | +2.1% |

| Rust build of race · ms | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| 6 builds per compiler | 251.243 → 253.342 (+0.8%) | 563.584 → 572.635 (+1.6%) | 486.725 → 524.469 (+7.8%) |
| 8 builds on a second runner | 261.235 → 262.309 (+0.4%) | 515.049 → 522.704 (+1.5%) | 512.940 → 506.406 (-1.3%) |

The [earlier macOS compilation warning](measurements.md#macos-rust-build-of-race) was +11.0% with 5 of 6 builds slower. The second runner measured +4.3%. The generated runtime now keeps the replay location with its own effect trace. Times include Rust generation, compilation and linking.

## Other timing signals

The [slowdown table](measurements.md#slowdown-signals) lists all 5 warnings among 879 comparisons. Linux had 1, Windows 1 and macOS 3. A warning requires both a median increase of at least 10% and slower results in at least 75% of paired observations. This rule applies to builds, processes, HTTP batch times and HTTP p95. Related warnings can come from the same batch.

- On macOS the 128-client `/health` p95 rose 8.6% in four rounds and 19.0% in twelve (9/12 slower). Compiling the large Rust list program took 26.0% longer. C11 `strings` took 15.8% longer to build and 11.1% less time to run.
- On Windows the one-client `/health` wall time rose 69.0% in four rounds. It fell 6.8% in twelve alternating rounds and rose 0.4% in balanced order. The [preceding run](https://github.com/Personed/Krygo/actions/runs/50711026463/job/156481340327) flagged the same short test and the alternating confirmation.
- The Linux `symbols` command took 5.892 ms versus 5.221 ms, an increase of 12.9% with all 20 pairs slower.

## Compiler and generated programs

Each multi-program row uses the geometric mean of the per-program median ratios. Each program in the suite carries the same weight.

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Compiler size | -4.3% | -7.7% | +5.7% |
| Clean compiler build | +1.3% | +8.6% | +6.2% |
| Check after a single edit | -1.0% | -1.4% | +1.6% |
| Build ten programs with Rust | +0.9% | +1.1% | +1.4% |
| Run ten programs with Rust | -0.1% | +0.1% | +2.3% |
| Build ten programs with C11 | +1.9% | +1.2% | +0.8% |
| Run ten programs with C11 | -0.7% | -1.0% | +2.5% |
| C11 string processing | -14.4% | -14.3% | -11.1% |
| Run four direct native programs | -0.1% | +0.2% | +7.7% |
| Vértice championship | -11.7% | -8.7% | -15.5% |

## HTTP methodology

Both alternating series use the same clients at 1, 8, 32 and 128 concurrent connections. The short run takes four rounds and the confirmation takes twelve. At 32 and 128 clients a barrier starts the first wave together. Wall time covers 200 requests per round on fresh loopback connections. P95 is the 190th request time in ascending order. The table reports the median of these round percentiles. At 128 clients the first wave makes up most of a round.

The [Windows controls](measurements.md#windows-loopback-checks) include a balanced twelve-round series at 1 and 8 clients and separate phase tests with a second copy of 1.1.0. The primary, confirmation and balanced series contain 172,800 timed Krygo requests. This excludes warm-ups, language controls, phase tests and earlier revisions.

## Reproduce the measurements

The comparison base is [v1.1.0](https://github.com/Personed/Krygo/commit/e4d6d2234defff1e7d7df68f0929e595ad69afde). The [measured revision](https://github.com/Personed/Krygo/commit/559f04de1d0055baf12466f146aa233fad9d1739) was tested as merge `cf6c8f2198de311367814fd22af9d2369cca0010`. Both have the same Git tree. Independent builds matched byte for byte on each platform. The [earlier report](https://github.com/Personed/Krygo/blob/c75532e0a1cdd1b138a2cd5be333214b616b6a5c/benchmarks/results/v1.2.0/README.md) remains available.

[Linux](linux/) · [Windows](windows/) · [macOS](macos/) · [Runner commands](../../../.github/workflows/ci.yml)

- Run `python3 -X utf8 benchmarks/results/v1.2.0/verify.py` from the repository root. It checks sample counts, platforms, revisions, workload answers, payloads, percentiles, compiler hashes and saved tables. Use `--write` to regenerate the CSV and tables.
- [sources.json](sources.json) identifies 34 Actions archives from eight runs with their SHA-256 digests, member paths and individual file hashes. Windows line endings are normalized to LF. The [earlier tuning and HTTP results](previous/) are excluded from the current CSV. Each row records medians, median absolute deviations, sample count, units, faster pairs where applicable and the raw sample path.
- The compiler comparison uses four paired clean offline builds after warm-up. The C11, direct, Rust and championship suites use six builds and twenty fresh processes per version. Rust repeats use eight builds and forty processes on a second runner. Each benchmark checks its expected output.
- The large module contains 1,936 of 2,304 functions. Its edit series has 60 pairs. The original list cases use 120 pairs. The larger workload has 2,097,152 entries and 40 pairs. Startup is included in process timings.
- Use [the API driver](../../api/run.py) with paths to both compilers and a new JSON file. Use its default settings for the primary series and `--rounds 12` for confirmation. The [regression check](../../regressions.py) now checks every measured Krygo concurrency level.
- A [separate local Linux experiment](measurements.md#local-linux-experiment-with-one-sequential-client) verified socket identity for each request with the 1.1.0 release, the measured Linux compiler and Rust 1.100.1. With one sequential client, persistent connections changed median p95 by -46.5% on `/health` and -34.0% on `/profile` relative to 1.1.0. These figures describe connection reuse only. Run `python3 -X utf8 benchmarks/results/v1.2.0/keepalive.py OLD NEW result.json` to repeat the experiment.

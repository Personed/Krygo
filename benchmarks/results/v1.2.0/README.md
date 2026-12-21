# Krygo 1.2.0 candidate vs 1.1.0

[PR #17](https://github.com/Personed/Krygo/pull/17) · [Measured run](https://github.com/Personed/Krygo/actions/runs/50705574883) · [All tables](measurements.md) · [CSV](comparison.csv) · [Provenance](sources.json)

## Concurrent HTTP on macOS ARM64

**The three recurring `/health` slowdowns fell below the project's warning criteria in both the four-round test and the twelve-round confirmation.** The longer test now includes 32 clients. Each round times 200 requests on fresh loopback connections to the same Vértice application. Wall time measures the entire batch. P95 is the 190th value after sorting each round’s 200 request times from fastest to slowest. The table compares medians in milliseconds, from 1.1.0 to 1.2.0.

| macOS ARM64 · ms | 4 rounds | 12 rounds |
| --- | ---: | ---: |
| 8 clients · wall | 39.938 → 43.874 (+9.9%) | 36.640 → 36.090 (-1.5%) |
| 32 clients · wall | 36.217 → 39.554 (+9.2%) | 37.055 → 34.587 (-6.7%) |
| 32 clients · p95 | 8.946 → 10.011 (+11.9%) | 8.723 → 8.228 (-5.7%) |

The two [original runs](measurements.md#macos-concurrent-health-checks) flagged all three measurements. The first optimization reduced allocator calls from 15 to 7 per health request. Its eight-client wall time still rose 15.8% in four rounds and fell 14.7% in twelve. The current build uses five calls on all three platforms. In the short run, each of the three timings was slower in two of four pairs. At 32 clients the p95 increase of 11.9% crossed only the magnitude threshold. In the longer run the slower counts were 6/12, 3/12 and 5/12 respectively. These samples show substantial variation between runs.

The [server](../../../src/runtime/server.rs) specializes the one-request loop separately from chunked and persistent connections. It initializes the read buffer once per listener, borrows the parsed request during routing and reuses small, cleared method, path and header buffers. Each request gets a new header map. The socket still closes after each ordinary reply. [Concurrent tests](../../../tests/server.py) exercise distinct and omitted headers, duplicates, oversized fields, connection close and replay. Allocation counts come from separate instrumented builds.

## Health checks across platforms

Each percentage compares median times against 1.1.0 on the same runner. Negative changes mean less time. [Absolute times](measurements.md#http-wall-time-across-four-rounds) and [twelve-round results](measurements.md#http-wall-time-across-twelve-confirmation-rounds) include both `/health` and `/profile`.

| Health check | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| 8 clients · wall · 4 rounds | -0.5% | -21.5% | +9.9% |
| 8 clients · wall · 12 rounds | +0.1% | +16.4% | -1.5% |
| 32 clients · wall · 4 rounds | -0.6% | -3.0% | +9.2% |
| 32 clients · wall · 12 rounds | -0.1% | +3.2% | -6.7% |
| 32 clients · p95 · 4 rounds | +1.4% | -3.7% | +11.9% |
| 32 clients · p95 · 12 rounds | -2.0% | +3.1% | -5.7% |

The primary series uses 1, 8, 32 and 128 clients. The alternating confirmation uses 1, 8 and 32. The [Windows controls](measurements.md#windows-loopback-checks) include a balanced twelve-round series at 1 and 8 and separate connection phase tests with a second copy of 1.1.0. There were 144,000 timed Krygo requests across the primary, confirmation and balanced runs. That count excludes warm-ups, language controls, phase tests and earlier revisions. At 128 clients a single wave accounts for most of a round.

## Other timing signals

Of 837 comparisons, 14 triggered warnings. Twelve were on macOS, one on Windows and one on Linux. None of the alternating twelve-round HTTP series met both thresholds.

- On macOS, eight-client `/health` p95 rose 19.8% in four rounds and fell 2.1% in twelve. The short `/profile` series also flagged wall time and p95 with 8 and 32 clients. Both fell in the longer run. At 128 clients, `/health` p95 rose 14.2% and `/profile` p95 rose 46.6%. There is no twelve-round test at 128. Other macOS warnings include the clean compiler build (+12.7%) and three application builds.
- On Windows, eight-client `/health` wall time changed by −21.5%, +16.4% and −9.1% in the short, confirmation and balanced runs. The confirmation was slower in eight of twelve pairs. The balanced one-client `/profile` p95 increased by 10.7%.
- Linux Rust UTF-8 execution took 12.8% longer on the second runner, with all 40 pairs slower. The main series measured +2.1%.

The [slowdown table](measurements.md#slowdown-signals) lists every series with a median increase of at least 10% and at least 75% of pairs slower. The rule covers build, process, HTTP wall time and HTTP p95. Related measurements can reflect the same event. Timing warnings are advisory.

## Compiler and generated programs

Percentages for multiple workloads use the geometric mean of per-program median ratios. Each program has equal weight within its suite.

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Compiler size | -4.4% | -7.9% | +4.3% |
| Clean compiler build | -0.9% | +4.7% | +12.7% |
| Check after a single edit | +1.5% | -1.1% | -1.3% |
| Build ten programs with Rust | +2.6% | +2.1% | -3.7% |
| Run ten programs with Rust | +0.3% | -0.1% | +1.9% |
| Build ten programs with C11 | +2.1% | +1.2% | +4.1% |
| Run ten programs with C11 | -1.3% | -1.4% | -0.7% |
| C11 string processing | -17.1% | -14.5% | -15.1% |
| Run four direct native programs | 0.0% | 0.0% | +1.1% |
| Vértice championship | +7.3% | -0.4% | -3.8% |

On Linux, C11 string processing fell from 14.053 to 11.655 ms. Its peak managed heap fell from 67,611 to 50,750 bytes. The GC workload used 24.3% less peak managed memory and took 4.0% longer. The UTF-8 test increased allocator calls from 1,058 to 5,481. See [Linux memory measurements](linux/host/summary.md) and the [earlier compiler tuning results](measurements.md#effect-of-the-last-compiler-changes).

## Reproduce the measurements

The comparison base is [v1.1.0](https://github.com/Personed/Krygo/commit/e4d6d2234defff1e7d7df68f0929e595ad69afde). The [measured revision](https://github.com/Personed/Krygo/commit/bc950440ff89805cae834743ecbd368e1b1a9359) was tested as merge `dcb05b772de78e715b9b612211f158f7699d3e05`. Both have the same Git tree. Independent builds matched byte for byte on each platform. The [earlier report](https://github.com/Personed/Krygo/blob/57b61ba628dcaf14b132162d672654e72d05e0ce/benchmarks/results/v1.2.0/README.md) remains available.

[Linux](linux/) · [Windows](windows/) · [macOS](macos/) · [Runner commands](../../../.github/workflows/ci.yml)

- Run `python3 -X utf8 benchmarks/results/v1.2.0/verify.py` from the repository root. It checks sample counts, platforms, revisions, workload answers, payloads, percentiles, compiler hashes and saved tables. Use `--write` to regenerate the CSV and tables.
- [sources.json](sources.json) identifies 25 Actions archives from five runs with their SHA-256 digests, member paths and individual file hashes. Windows line endings are normalized to LF. The [earlier tuning and HTTP results](previous/) are excluded from the current CSV. Each row records medians, median absolute deviations, sample count, units, faster pairs where applicable and the raw sample path.
- The compiler comparison uses four paired clean offline builds after warm-up. The C11, direct, Rust and championship suites use six builds and twenty fresh processes per version. Rust repeats use eight builds and forty processes on a second runner. Each benchmark checks its expected output.
- The large module contains 1,936 of 2,304 functions. Its edit series has 60 pairs. The original list cases use 120 pairs. The larger workload has 2,097,152 entries and 40 pairs. Startup is included in process timings.
- Use [the API driver](../../api/run.py) with paths to both compilers and a new JSON file. Use its default settings for the primary series and `--rounds 12` for confirmation. The [regression check](../../regressions.py) now checks every measured Krygo concurrency level.
- A [separate local Linux experiment](measurements.md#local-linux-experiment-with-one-sequential-client) verified socket identity for each request using the 1.1.0 release, the measured Linux compiler and Rust 1.100.1. With one sequential client, persistent connections reduced median p95 by 30.9% on `/health` and 17.3% on `/profile` relative to 1.1.0. These figures describe connection reuse only. Run `python3 -X utf8 benchmarks/results/v1.2.0/keepalive.py OLD NEW result.json` to repeat it.

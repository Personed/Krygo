# Krygo 1.3.0 vs 1.2.0

[PR #18](https://github.com/Personed/Krygo/pull/18) · [Measured revision d75d364](https://github.com/Personed/Krygo/commit/d75d3646a44b14d2272ba6a78ea28245de582a81) · [Actions run 50944983171](https://github.com/Personed/Krygo/actions/runs/50944983171) · [All 1,070 comparisons](comparison.csv)

[Full comparison after the Windows changes](follow-up/README.md) · [Windows HTTP retests](http.md)

GitHub built the PR test merge `41d0d817c4e4f029c617a6ac1c350e3550328956` against [v1.2.0](https://github.com/Personed/Krygo/commit/323b0931ae3471d63bd474a03d38ae7375350856). Independent compiler builds matched on each platform. The Windows HTTP client ran out of socket resources during the first run (WinError 10055). The Windows replica and its dependent checks ran again. The report uses the complete replacement series, without combining partial samples.

Each cell shows the 1.2 and 1.3 medians in milliseconds unless another unit is specified. Lower times and byte counts are better. Higher throughput is better. The [warnings and retests](#warnings-and-retests) section lists repeated slowdowns.

## Highlights

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Check 50,000 functions | -12.8% | -5.8% | -6.6% |
| Edit one of 50,000 functions | -11.5% | -5.5% | -21.0% |
| Cache bytes for 50,000 functions | -32.3% | -32.3% | -32.3% |
| Native lists with 30,000 entries | -39.6% | -30.8% | -44.2% |
| Verify one million events | -52.3% | -76.1% | -52.8% |
| Persistent HTTP session p95, 32 clients | -30.5% | -2.4% | -65.8% |
| C11 managed peak, six programs | -23.1% | -23.1% | -23.1% |

All three platforms used less cache space on large projects and verified recordings faster. Building Krygo itself took longer on all three platforms. The Windows eight-client HTTP test and the unchanged 10,000-function macOS check each crossed the slowdown threshold twice. See [the goals](#performance-goals) for the smaller edit workload and the remaining targets.

## Compiler

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| 10,000 functions, fresh check | 29.287 → 27.625 (-5.7%) | 31.293 → 30.319 (-3.1%) | 38.088 → 36.487 (-4.2%) |
| 10,000 functions, unchanged | 2.137 → 2.119 (-0.8%) | 7.991 → 7.658 (-4.2%) | 10.587 → 11.746 (+11.0%) |
| 10,000 functions, one edit | 2.865 → 2.826 (-1.4%) | 9.984 → 9.944 (-0.4%) | 12.593 → 12.409 (-1.5%) |
| 10,000 functions, cache (bytes) | 20,754 → 14,585 | 20,754 → 14,585 | 20,754 → 14,585 |
| 10,000 functions, persistent edit in 1.3 only | 0.623 ms | 2.819 ms | 1.870 ms |
| 50,000 functions, fresh check | 160.255 → 139.713 (-12.8%) | 193.344 → 182.134 (-5.8%) | 183.487 → 171.397 (-6.6%) |
| 50,000 functions, unchanged | 4.800 → 4.842 (+0.9%) | 9.525 → 9.824 (+3.1%) | 25.053 → 23.339 (-6.8%) |
| 50,000 functions, one edit | 7.113 → 6.298 (-11.5%) | 12.574 → 11.884 (-5.5%) | 25.988 → 20.523 (-21.0%) |
| 50,000 functions, cache (bytes) | 33,378 → 22,604 | 33,378 → 22,604 | 33,378 → 22,604 |
| 50,000 functions, persistent edit in 1.3 only | 0.736 ms | 3.062 ms | 3.166 ms |
| Edit in a 1,936-function module, 60 pairs | 2.365 → 2.362 (-0.1%) | 9.290 → 9.292 (+0.0%) | 9.225 → 9.901 (+7.3%) |
| Cache bytes for the 2,304-function fixture | -11.4% | -11.4% | -11.4% |
| Build the compiler | 6,861.480 → 7,754.135 (+13.0%) | 11,497.287 → 12,745.531 (+10.9%) | 8,430.957 → 9,084.649 (+7.8%) |
| Compiler size | +10.1% | +10.6% | +10.3% |

One-shot checks include process startup. Persistent checks keep typed code in memory and have no 1.2 equivalent. Compiler builds measure the time to build Krygo itself. The next table shows the geometric mean of per-program ratios for building and running applications.

## Build and run applications

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Default backend, build | +0.8% | -0.4% | +0.2% |
| Default backend, execution | +0.8% | +0.0% | +2.9% |
| Default on a second runner, build | +0.8% | -1.2% | -0.8% |
| Default on a second runner, execution | +0.5% | -0.4% | +0.7% |
| C11, build | +5.8% | +6.0% | +3.6% |
| C11, execution | -2.1% | -1.3% | -3.6% |
| Native scalar programs, build | +2.1% | +1.3% | -1.8% |
| Native scalar programs, execution | -0.1% | -0.1% | +5.0% |
| Vértice championship | 37.257 → 38.455 (+3.2%) | 143.826 → 141.349 (-1.7%) | 58.191 → 59.530 (+2.3%) |
| UTF-8, 10 MB | 33.963 → 33.958 (-0.0%) | 191.803 → 216.238 (+12.7%) | 144.999 → 138.252 (-4.7%) |
| 30,000 names and scores, native target | 8.334 → 5.032 (-39.6%) | 11.897 → 8.232 (-30.8%) | 13.386 → 7.473 (-44.2%) |
| Verify 100,000 events | 12.166 → 6.534 (-46.3%) | 19.537 → 7.510 (-61.6%) | 22.276 → 14.924 (-33.0%) |
| Replay 100,000 events | 58.723 → 58.433 (-0.5%) | 120.973 → 115.203 (-4.8%) | 123.457 → 101.470 (-17.8%) |
| Verify 1,000,000 events | 110.262 → 52.614 (-52.3%) | 151.500 → 36.147 (-76.1%) | 160.680 → 75.804 (-52.8%) |
| Replay 1,000,000 events | 595.573 → 584.104 (-1.9%) | 1,037.429 → 975.330 (-6.0%) | 1,097.202 → 889.674 (-18.9%) |

## Memory

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| C11 managed peak, six programs | -23.1% | -23.1% | -23.1% |
| C11 reserved peak, six programs | -23.2% | -23.2% | -23.2% |
| strings managed peak | -32.6% | -32.6% | -32.6% |
| gc managed peak | -14.6% | -14.6% | -14.6% |
| list managed peak | -24.3% | -24.3% | -24.3% |
| map managed peak | -20.7% | -20.7% | -20.7% |
| inspect managed peak | -11.2% | -11.2% | -11.2% |
| utf8 managed peak | -32.7% | -32.7% | -32.7% |
| HTTP RSS change, KiB from 1,024 to 9,216 requests | +0 → +8 | +0 → +28 | +16 → +0 |

On Linux the allocator wrapper counted 3,749 → 100 calls for strings (-97.3%). The wrapper measures calls in the generated program. C11 diagnostics reported zero live and cached bytes at exit. No sustained RSS growth warning was triggered. These samples cannot exclude slower leaks.

## HTTP

The scale suite compares the serial 1.2 listener with four opt-in 1.3 workers. Each persistent client completes three requests on its connection. The session p95 includes setup and all three responses. The Vértice API uses fresh connections with default settings in both versions.

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| 1 client, persistent p95 | 0.309 → 0.271 (-12.4%) | 0.370 → 0.350 (-5.6%) | 0.958 → 1.187 (+23.9%) |
| 1 client, persistent requests/s | +9.9% | +8.0% | -18.8% |
| 8 clients, persistent p95 | 1.282 → 1.062 (-17.1%) | 1.414 → 2.310 (+63.3%) | 2.300 → 1.174 (-49.0%) |
| 8 clients, persistent requests/s | +21.6% | -7.6% | +93.4% |
| 32 clients, persistent p95 | 4.549 → 3.162 (-30.5%) | 5.909 → 5.770 (-2.4%) | 8.159 → 2.786 (-65.8%) |
| 32 clients, persistent requests/s | +33.3% | +4.5% | +151.5% |
| 128 clients, persistent p95 | 18.492 → 12.518 (-32.3%) | 24.860 → 27.426 (+10.3%) | 29.545 → 10.864 (-63.2%) |
| 128 clients, persistent requests/s | +36.0% | -7.5% | +127.6% |
| 512 clients, persistent p95 | 1,462.841 → 1,250.715 (-14.5%) | 1,028.037 → 1,027.621 (-0.0%) | 146.388 → 71.700 (-51.0%) |
| 512 clients, persistent requests/s | +1.0% | -0.3% | +79.3% |
| Second client during 250 ms of idle time | 250.843 → 0.181 (-99.9%) | 254.969 → 0.501 (-99.8%) | 254.531 → 13.031 (-94.9%) |
| 32 streams, p95 | 5.669 → 5.425 (-4.3%) | 4.120 → 4.379 (+6.3%) | 3.272 → 2.839 (-13.2%) |
| TLS 1.3 with Bearer checks, eight clients, p95 | 49.926 → 6.064 (-87.9%) | 10.151 → 9.067 (-10.7%) | 10.944 → 6.775 (-38.1%) |
| Vértice `/health`, 32 clients, p95 (12 pairs) | 7.818 → 7.998 (+2.3%) | 8.337 → 8.437 (+1.2%) | 10.137 → 10.172 (+0.3%) |
| Vértice `/health`, 128 clients, requests/s (12 pairs) | -1.6% | +4.5% | -0.2% |
| Vértice `/profile`, 32 clients, p95 (12 pairs) | 8.539 → 8.730 (+2.2%) | 26.032 → 25.864 (-0.6%) | 8.496 → 9.760 (+14.9%) |
| Vértice `/profile`, 128 clients, requests/s (12 pairs) | +0.8% | +0.4% | -7.0% |

## Performance goals

The scorecard uses the first paired series even when the retest is faster. Check and cache targets use the 2,304-function fixture with 1,936 functions in the edited file. Build and memory figures use geometric means over the ten default programs and six C11 workloads respectively.

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Fresh check, target −15% | -2.0% | -2.0% | -2.6% |
| One body edit, target −25% | -0.1% | +0.0% | +7.3% |
| Check cache, target −30% | -11.4% | -11.4% | -11.4% |
| Application build, target −10% | +0.8% | -0.4% | +0.2% |
| String allocation calls, target −20% | -97.3% | Uninstrumented | Uninstrumented |
| Managed peak, target −15% | -23.1% | -23.1% | -23.1% |
| Persistent p95 at 32 clients, target −25% | -30.5% | -2.4% | -65.8% |
| Persistent requests/s at 128 clients, target +50% | +36.0% | -7.5% | +127.6% |

## Warnings and retests

A warning requires a median slowdown of at least 10% with at least 75% of pairs slower. The scale suite repeats flagged workloads with 12 additional pairs. The Vértice API suite always runs both four and twelve pairs. The default Rust backend has a second independent runner. The CSV retains both series and leaves percentage change blank for a zero baseline.

- Linux had 1 warning across all series, including 0 in the initial scale tests.
- Windows had 8 warnings across all series, including 3 in the initial scale tests.
- macOS had 9 warnings across all series, including 3 in the initial scale tests.

The following warnings crossed both thresholds again.

- Windows · scale · `persistent-8` · p95_session
- macOS · scale · `project-10000-unchanged` · elapsed

| System | Suite | Case | Metric | Initial | Retest | Slower pairs in retest | Repeated warning |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Windows | scale | persistent-8 | p95_session | +63.3% | 1.480 → 2.301 ms (+55.5%) | 12/12 | yes |
| macOS | scale | project-10000-unchanged | elapsed | +11.0% | 12.571 → 14.868 ms (+18.3%) | 10/12 | yes |
| Windows | scale | utf8-10MB | elapsed | +12.7% | 177.262 → 178.028 ms (+0.4%) | 10/12 | no |
| Windows | scale | persistent-128 | p95_session | +10.3% | 20.714 → 26.552 ms (+28.2%) | 7/12 | no |
| Windows | api | /health x8 | wall | +32.1% | 95.339 → 83.084 ms (-12.9%) | 5/12 | no |
| Windows | api | /health x8 | p95 | +30.2% | 16.247 → 14.645 ms (-9.9%) | 7/12 | no |
| Windows | api | /health x128 | wall | +20.4% | 39.181 → 37.476 ms (-4.4%) | 3/12 | no |
| macOS | scale | persistent-1 | p95_session | +23.9% | 0.804 → 0.807 ms (+0.3%) | 9/12 | no |
| macOS | scale | persistent-1 | per_request | +21.8% | 0.333 → 0.323 ms (-3.0%) | 8/12 | no |
| macOS | api | /health x1 | wall | +14.5% | 67.250 → 66.552 ms (-1.0%) | 6/12 | no |
| macOS | api | /health x1 | p95 | +17.6% | 0.502 → 0.572 ms (+13.8%) | 6/12 | no |
| macOS | api | /profile x128 | wall | +16.7% | 47.745 → 51.353 ms (+7.6%) | 6/12 | no |

The table covers initial warnings with a matching retest. Other warnings, individual medians, median absolute deviations and sample counts appear in [comparison.csv](comparison.csv). Shared-runner load can affect short measurements. The Windows and macOS archives include 18-round socket phase controls.

## Reproduce

[Linux](linux.zip) · [Windows](windows.zip) · [macOS](macos.zip) · [Source manifest](sources.json) · [Scale methodology](../../scale.md)

Run `python -X utf8 benchmarks/results/v1.3.0/verify.py` from the checkout with Python 3.12. The verifier checks 102 original member digests, paired workload coverage, expected program answers, compiler identities, response hashes and collector bounds. It rebuilds the CSV and the report in memory for both runs, then verifies the Windows retests. Use `--write` to regenerate the tables. Each ZIP preserves the selected reports and their original line endings. The first component in a CSV source path names the corresponding ZIP.

To repack the GitHub artifacts before they expire, save each artifact and its API metadata as `ID.zip` and `ID.json` in a separate directory and run `python benchmarks/results/v1.3.0/collect.py DIRECTORY`. The collector checks each download against GitHub's SHA-256 and checks the compiler bytes against the build record.

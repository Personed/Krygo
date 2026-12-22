# Krygo 1.3.0 vs 1.2.0

[PR #18](https://github.com/Personed/Krygo/pull/18) · [Measured revision cc324ff](https://github.com/Personed/Krygo/commit/cc324ff7339da9ff68bcf05892dc0a22b013e819) · [Actions run 50963642673](https://github.com/Personed/Krygo/actions/runs/50963642673) · [All 1,062 comparisons](comparison.csv)

[Original comparison](../README.md) · [Windows HTTP retests](../http.md)

GitHub built the PR test merge `ab258e1fde1593926dbbf2201690abf99b9d6fd8` against [v1.2.0](https://github.com/Personed/Krygo/commit/323b0931ae3471d63bd474a03d38ae7375350856). Independent compiler builds matched on each platform. All rows in the CSV come from the revised scheduler run. The separate Windows retests also include the earlier revisions.

Each cell shows the 1.2 and 1.3 medians in milliseconds unless another unit is specified. Lower times and byte counts are better. Higher throughput is better. The [warnings and retests](#warnings-and-retests) section lists repeated slowdowns.

## Highlights

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Check 50,000 functions | -11.1% | -6.7% | -0.6% |
| Edit one of 50,000 functions | -15.1% | -20.1% | -36.0% |
| Cache bytes for 50,000 functions | -32.3% | -32.3% | -32.3% |
| Native lists with 30,000 entries | -47.5% | -33.3% | -39.6% |
| Verify one million events | -45.3% | -71.9% | -52.2% |
| Persistent HTTP session p95, 32 clients | -51.1% | -12.1% | -61.7% |
| C11 managed peak, six programs | -23.1% | -23.1% | -23.1% |

All three platforms used less cache space on large projects and verified recordings faster. Building Krygo itself took longer on all three platforms. The [Windows HTTP retests](../http.md) compare the original and revised schedulers against the release on the same runners. See [the goals](#performance-goals) for the smaller edit workload and the remaining targets.

## Compiler

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| 10,000 functions, fresh check | 21.870 → 21.021 (-3.9%) | 50.462 → 52.051 (+3.1%) | 17.487 → 17.404 (-0.5%) |
| 10,000 functions, unchanged | 1.418 → 1.398 (-1.3%) | 14.720 → 15.059 (+2.3%) | 8.166 → 6.538 (-19.9%) |
| 10,000 functions, one edit | 1.802 → 1.814 (+0.7%) | 17.517 → 17.641 (+0.7%) | 5.676 → 5.635 (-0.7%) |
| 10,000 functions, cache (bytes) | 20,754 → 14,585 | 20,754 → 14,585 | 20,754 → 14,585 |
| 10,000 functions, persistent edit in 1.3 only | 0.288 ms | 6.811 ms | 0.693 ms |
| 50,000 functions, fresh check | 142.447 → 126.663 (-11.1%) | 267.915 → 249.966 (-6.7%) | 80.061 → 79.555 (-0.6%) |
| 50,000 functions, unchanged | 3.489 → 3.515 (+0.8%) | 19.233 → 19.622 (+2.0%) | 12.864 → 12.565 (-2.3%) |
| 50,000 functions, one edit | 4.772 → 4.049 (-15.1%) | 100.107 → 79.938 (-20.1%) | 15.028 → 9.617 (-36.0%) |
| 50,000 functions, cache (bytes) | 33,378 → 22,604 | 33,378 → 22,604 | 33,378 → 22,604 |
| 50,000 functions, persistent edit in 1.3 only | 0.622 ms | 7.823 ms | 1.016 ms |
| Edit in a 1,936-function module, 60 pairs | 1.502 → 1.533 (+2.1%) | 19.235 → 19.127 (-0.6%) | 5.733 → 6.095 (+6.3%) |
| Cache bytes for the 2,304-function fixture | -11.4% | -11.4% | -11.4% |
| Build the compiler | 5,996.635 → 6,730.958 (+12.2%) | 18,112.717 → 18,547.201 (+2.4%) | 9,657.825 → 10,113.700 (+4.7%) |
| Compiler size | +10.2% | +10.6% | +10.3% |

One-shot checks include process startup. Persistent checks keep typed code in memory and have no 1.2 equivalent. Compiler builds measure the time to build Krygo itself. The next table shows the geometric mean of per-program ratios for building and running applications.

## Build and run applications

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Default backend, build | +0.6% | +0.7% | -0.9% |
| Default backend, execution | +0.2% | -3.2% | -0.8% |
| Default on a second runner, build | +1.4% | +0.0% | +0.1% |
| Default on a second runner, execution | +0.9% | -0.9% | -1.0% |
| C11, build | +5.9% | +5.1% | +4.3% |
| C11, execution | -0.2% | -1.2% | -5.8% |
| Native scalar programs, build | +2.2% | -1.1% | -6.3% |
| Native scalar programs, execution | -0.0% | +0.0% | +1.7% |
| Rolling telemetry window, C11 GC | 26.472 → 29.274 (+10.6%) | 37.492 → 37.727 (+0.6%) | 18.988 → 17.861 (-5.9%) |
| Vértice championship | 63.756 → 63.989 (+0.4%) | 144.166 → 140.600 (-2.5%) | 61.650 → 63.292 (+2.7%) |
| UTF-8, 10 MB | 29.499 → 29.219 (-0.9%) | 197.234 → 201.226 (+2.0%) | 67.580 → 67.745 (+0.2%) |
| 30,000 names and scores, native target | 7.567 → 3.976 (-47.5%) | 22.680 → 15.120 (-33.3%) | 6.517 → 3.936 (-39.6%) |
| Verify 100,000 events | 10.357 → 5.989 (-42.2%) | 32.455 → 13.641 (-58.0%) | 15.352 → 8.224 (-46.4%) |
| Replay 100,000 events | 35.668 → 34.249 (-4.0%) | 206.979 → 204.620 (-1.1%) | 73.819 → 59.863 (-18.9%) |
| Verify 1,000,000 events | 97.224 → 53.195 (-45.3%) | 262.075 → 73.720 (-71.9%) | 122.093 → 58.344 (-52.2%) |
| Replay 1,000,000 events | 350.802 → 339.833 (-3.1%) | 1,821.220 → 1,802.942 (-1.0%) | 760.133 → 612.112 (-19.5%) |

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
| HTTP RSS change, KiB from 1,024 to 9,216 requests | +0 → +8 | +0 → +4 | +16 → +0 |

On Linux the allocator wrapper counted 3,749 → 100 calls for strings (-97.3%). The wrapper measures calls in the generated program. C11 diagnostics reported zero live and cached bytes at exit. No sustained RSS growth warning was triggered. These samples cannot exclude slower leaks.

The Linux GC workload kept a rolling window and a snapshot of older records. Managed peak was 125,264 → 106,976 bytes, collections 602 → 863, and allocator calls 10,445 → 1,247. The execution table shows the timing cost.

A separate [local Linux run](../gc-linux.json) measured the same GC workload at `cc324ff` with GCC 14.2 and Rust 1.100.0. The median changed from 29.398 to 30.295 ms (+3.1%, 46/60 pairs slower). It used `benchmarks/compare_host.py` with two measured builds and 60 alternating pairs. These extra samples are separate from the Actions measurements and CSV.

## HTTP

The scale suite compares the serial 1.2 listener with four opt-in 1.3 workers. Each persistent client completes three requests on its connection. The session p95 includes setup and all three responses. The Vértice API uses fresh connections with default settings in both versions.

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| 1 client, persistent p95 | 0.281 → 0.262 (-6.9%) | 0.747 → 0.685 (-8.3%) | 0.541 → 0.712 (+31.5%) |
| 1 client, persistent requests/s | +6.8% | +5.9% | -21.4% |
| 8 clients, persistent p95 | 1.180 → 0.690 (-41.5%) | 3.463 → 2.881 (-16.8%) | 2.110 → 1.072 (-49.2%) |
| 8 clients, persistent requests/s | +59.9% | +18.3% | +97.9% |
| 32 clients, persistent p95 | 4.469 → 2.185 (-51.1%) | 13.582 → 11.936 (-12.1%) | 6.040 → 2.312 (-61.7%) |
| 32 clients, persistent requests/s | +79.1% | +6.1% | +126.2% |
| 128 clients, persistent p95 | 15.611 → 8.765 (-43.9%) | 53.650 → 53.905 (+0.5%) | 23.873 → 8.201 (-65.6%) |
| 128 clients, persistent requests/s | +59.7% | -3.1% | +130.9% |
| 512 clients, persistent p95 | 1,461.565 → 1,267.402 (-13.3%) | 1,043.925 → 1,039.736 (-0.4%) | 109.407 → 70.653 (-35.4%) |
| 512 clients, persistent requests/s | +15.9% | +0.4% | +47.8% |
| Second client during 250 ms of idle time | 251.004 → 0.161 (-99.9%) | 255.571 → 0.899 (-99.6%) | 255.268 → 5.147 (-98.0%) |
| 32 streams, p95 | 2.317 → 2.331 (+0.6%) | 9.447 → 9.784 (+3.6%) | 2.120 → 2.052 (-3.2%) |
| TLS 1.3 with Bearer checks, eight clients, p95 | 296.107 → 5.916 (-98.0%) | 18.346 → 17.078 (-6.9%) | 11.724 → 6.945 (-40.8%) |
| Vértice `/health`, 32 clients, p95 (12 pairs) | 7.015 → 7.091 (+1.1%) | 20.419 → 19.898 (-2.6%) | 5.863 → 6.135 (+4.6%) |
| Vértice `/health`, 128 clients, requests/s (12 pairs) | +0.3% | -0.6% | -4.9% |
| Vértice `/profile`, 32 clients, p95 (12 pairs) | 7.469 → 7.366 (-1.4%) | 26.924 → 26.774 (-0.6%) | 5.070 → 5.095 (+0.5%) |
| Vértice `/profile`, 128 clients, requests/s (12 pairs) | +0.7% | +0.9% | -2.7% |

### Windows Vértice controls

Each round requests `/health` 200 times over new connections with default settings. Compare the regular 12-pair retest with the order-balanced run and the independent 18-round socket measurements. Each cell gives the median change against 1.2.0 and the number of slower pairs.

| Clients | Metric | 12-pair retest | Balanced order | Socket phases |
| ---: | --- | ---: | ---: | ---: |
| 1 | Wall time | +15.0% (9/12) | -2.5% (7/12) | +14.7% (11/18) |
| 1 | p95 | +0.8% (10/12) | -0.0% (7/12) | +1.3% (11/18) |
| 8 | Wall time | -7.9% (1/12) | +3.3% (7/12) | +5.7% (9/18) |
| 8 | p95 | -19.9% (3/12) | -1.3% (7/12) | +23.7% (10/18) |

## Performance goals

The scorecard uses the first paired series even when the retest is faster. Check and cache targets use the 2,304-function fixture with 1,936 functions in the edited file. Build and memory figures use geometric means over the ten default programs and six C11 workloads respectively.

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Fresh check, target −15% | -2.2% | -3.8% | -2.6% |
| One body edit, target −25% | +2.1% | -0.6% | +6.3% |
| Check cache, target −30% | -11.4% | -11.4% | -11.4% |
| Application build, target −10% | +0.6% | +0.7% | -0.9% |
| String allocation calls, target −20% | -97.3% | Uninstrumented | Uninstrumented |
| Managed peak, target −15% | -23.1% | -23.1% | -23.1% |
| Persistent p95 at 32 clients, target −25% | -51.1% | -12.1% | -61.7% |
| Persistent requests/s at 128 clients, target +50% | +59.7% | -3.1% | +130.9% |

## Warnings and retests

A warning requires a median slowdown of at least 10% with at least 75% of pairs slower. The scale suite repeats flagged workloads with 12 additional pairs. The Vértice API suite always runs both four and twelve pairs. The default Rust backend has a second independent runner. The CSV retains both series and leaves percentage change blank for a zero baseline.

- Linux had 2 warnings across all series, including 0 in the initial scale tests.
- Windows had 5 warnings across all series, including 0 in the initial scale tests.
- macOS had 7 warnings across all series, including 2 in the initial scale tests.

The following warnings crossed both thresholds again.

- Windows · api · `/health x1` · wall

| System | Suite | Case | Metric | Initial | Retest | Slower pairs in retest | Repeated warning |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Windows | api | /health x1 | wall | +84.3% | 549.251 → 631.528 ms (+15.0%) | 9/12 | yes |
| Windows | api | /health x8 | wall | +22.1% | 133.573 → 123.059 ms (-7.9%) | 1/12 | no |
| Windows | api | /health x8 | p95 | +108.0% | 18.141 → 14.530 ms (-19.9%) | 3/12 | no |
| Windows | api | /profile x1 | wall | +16.5% | 657.616 → 670.857 ms (+2.0%) | 6/12 | no |
| macOS | scale | persistent-1 | p95_session | +31.5% | 0.590 → 0.637 ms (+7.9%) | 10/12 | no |
| macOS | scale | persistent-1 | per_request | +28.2% | 0.242 → 0.258 ms (+6.3%) | 10/12 | no |
| macOS | api | /health x1 | wall | +10.3% | 36.002 → 36.348 ms (+1.0%) | 7/12 | no |
| macOS | api | /health x1 | p95 | +10.2% | 0.197 → 0.193 ms (-2.2%) | 7/12 | no |
| macOS | api | /profile x32 | wall | +12.1% | 25.735 → 25.056 ms (-2.6%) | 5/12 | no |

The table covers initial warnings with a matching retest. Other warnings, individual medians, median absolute deviations and sample counts appear in [comparison.csv](comparison.csv). Shared-runner load can affect short measurements. The Windows and macOS archives include 18-round socket phase controls.

## Reproduce

[Linux](linux.zip) · [Windows](windows.zip) · [macOS](macos.zip) · [Source manifest](sources.json) · [Scale methodology](../../../scale.md)

Run `python -X utf8 benchmarks/results/v1.3.0/verify.py` from the checkout with Python 3.12. The verifier checks 102 original member digests, paired workload coverage, expected program answers, compiler identities, response hashes and collector bounds. It rebuilds the CSV and the report in memory for both runs, then verifies the Windows retests. Use `--write` to regenerate the tables. Each ZIP preserves the selected reports and their original line endings. The first component in a CSV source path names the corresponding ZIP.

To repack the GitHub artifacts before they expire, save each artifact and its API metadata as `ID.zip` and `ID.json` in a separate directory and run `python benchmarks/results/v1.3.0/collect.py DIRECTORY --follow-up`. The collector checks each download against GitHub's SHA-256 and checks the compiler bytes against the build record.

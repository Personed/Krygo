# Krygo 1.4.0 candidate vs 1.3.0

[PR #19](https://github.com/Personed/Krygo/pull/19) · [Actions run 51128166737](https://github.com/Personed/Krygo/actions/runs/51128166737) · [Measured head e60c7d135](https://github.com/Personed/Krygo/commit/e60c7d135e684fe6120c8ca552db5b67a47895d8) · [Baseline v1.3.0](https://github.com/Personed/Krygo/commit/fa96e011ab200a891836181a507cdacf3034a0f6)

The test merge was `012b9f8ab4470d70b455aca62d5147b79d1961b8`. The compiler and its independent rebuild had identical SHA-256 hashes on each platform. The [CSV](comparison.csv) contains 1,197 comparisons from 104 original files. [Source manifest](sources.json) · [Linux](linux.zip) · [Windows](windows.zip) · [macOS](macos.zip)

The largest reductions are in the build time of the ordered map example and in verification of a log with repeated output. Building Krygo itself took longer and produced larger executables on all three platforms. The 32-client persistent HTTP test on macOS also showed a slowdown in the confirmation run.

Cells give median values for 1.3.0 → 1.4.0, then the change relative to 1.3.0. Times are milliseconds unless marked otherwise. Lower is better except for requests per second. A ⚠ marks a monitored time that rose by at least 10% with at least 75% of paired samples slower. Timings are advisory. The CSV includes pair counts, median absolute deviations, warnings and original filenames.

## Compiler and editor

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Clean compiler build, four pairs | 7,296.787 → 8,259.360 (+13.2%) ⚠ | 16,277.067 → 18,502.006 (+13.7%) ⚠ | 9,949.617 → 11,638.919 (+17.0%) ⚠ |
| Compiler size, bytes | 1,825,472 → 2,032,088 (+11.3%) | 1,444,352 → 1,621,504 (+12.3%) | 1,596,960 → 1,769,680 (+10.8%) |
| Full check, 50k functions | 152.133 → 152.836 (+0.5%) | 233.750 → 233.957 (+0.1%) | 132.534 → 112.643 (-15.0%) |
| Unchanged, 50k | 5.024 → 5.084 (+1.2%) | 13.962 → 14.024 (+0.4%) | 19.455 → 19.759 (+1.6%) |
| Edit from disk, 50k | 5.988 → 6.039 (+0.8%) | 16.873 → 17.190 (+1.9%) | 15.513 → 14.953 (-3.6%) |
| Server edit, 10k | 0.702 → 0.696 (-0.9%) | 2.985 → 3.004 (+0.7%) | 1.668 → 1.588 (-4.8%) |
| Server edit, 50k | 0.940 → 0.825 (-12.3%) | 3.668 → 3.451 (-5.9%) | 1.814 → 1.711 (-5.7%) |
| Edit, 2,304 functions, 60 pairs | 2.476 → 2.493 (+0.7%) | 12.291 → 12.338 (+0.4%) | 7.890 → 7.622 (-3.4%) |
| Signature edit | 7.616 → 7.667 (+0.7%) | 26.247 → 26.676 (+1.6%) | 11.980 → 12.169 (+1.6%) |

The first two rows measure Krygo itself. Both compiler servers remained running for 12 alternating edits after two warmups. Each request rechecked one body. The disk tests include starting the CLI. They exercise separate caches.

## Generated programs and replay

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Native map build | 197.470 → 1.510 (-99.2%) | 237.962 → 6.496 (-97.3%) | 247.064 → 10.306 (-95.8%) |
| Native map execution | 2.087 → 1.953 (-6.4%) | 14.775 → 12.898 (-12.7%) | 8.544 → 12.565 (+47.1%) ⚠ |
| Native lists, 30k entries | 5.692 → 4.951 (-13.0%) | 11.386 → 10.452 (-8.2%) | 6.002 → 5.399 (-10.0%) |
| Vértice, 720 races | 59.113 → 62.124 (+5.1%) | 140.407 → 141.313 (+0.6%) | 68.200 → 65.085 (-4.6%) |
| C11 rolling telemetry | 23.814 → 21.735 (-8.7%) | 36.220 → 36.058 (-0.4%) | 20.740 → 19.425 (-6.3%) |
| UTF-8, 10 MB | 50.562 → 50.558 (-0.0%) | 195.846 → 198.244 (+1.2%) | 95.145 → 93.676 (-1.5%) |
| Verify 1M events | 62.663 → 7.613 (-87.9%) | 50.134 → 11.074 (-77.9%) | 87.662 → 14.928 (-83.0%) |
| Replay 1M events | 698.801 → 700.407 (+0.2%) | 1,734.101 → 1,798.378 (+3.7%) | 1,019.809 → 988.505 (-3.1%) |

The map workload performs 16,384 updates, keeps a snapshot, removes 256 keys and checks the total 81995244. The native target selected C11 on 1.3 and direct code on 1.4. Verification can coalesce identical frames. This input repeats one output event a million times. Replay executes the C11 application and checks its complete output.

Geometric mean change across the same programs in each suite. Each program has equal weight.

| Suite | Metric | Linux | Windows | macOS |
| --- | --- | ---: | ---: | ---: |
| C11 | build | +0.8% | +0.3% | +0.7% |
| C11 | process | -1.7% | -0.3% | +0.1% |
| Native scalar | build | +2.0% | +1.0% | -16.6% |
| Native scalar | process | -0.0% | -0.1% | -0.7% |
| Rust | build | +0.6% | -0.2% | -1.0% |
| Rust | process | -0.3% | -0.0% | -1.0% |
| Rust repeat | build | -0.5% | +0.5% | +0.3% |
| Rust repeat | process | +0.0% | -0.1% | -0.7% |

## C11 managed heap

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| UTF-8, peak bytes | 33,520 → 17,168 (-48.8%) | 33,520 → 17,168 (-48.8%) | 33,520 → 17,168 (-48.8%) |
| Strings, peak bytes | 34,192 → 17,712 (-48.2%) | 34,192 → 17,712 (-48.2%) | 34,192 → 17,712 (-48.2%) |
| List, peak bytes | 153,840 → 131,168 (-14.7%) | 153,840 → 131,168 (-14.7%) | 153,840 → 131,168 (-14.7%) |
| Map, peak bytes | 88,224 → 88,224 (+0.0%) | 88,224 → 88,224 (+0.0%) | 88,224 → 88,224 (+0.0%) |
| Read-only list, peak bytes | 153,840 → 153,840 (+0.0%) | 153,840 → 153,840 (+0.0%) | 153,840 → 153,840 (+0.0%) |
| Telemetry, peak bytes | 106,976 → 108,896 (+1.8%) | 106,976 → 108,896 (+1.8%) | 106,976 → 108,896 (+1.8%) |

The six C11 programs ended with zero live and cached bytes. The peak counts managed allocations. Process RSS, reserved storage and direct arena usage have different scopes. See the [direct memory tests](../../../tests/native14.py) for the 1 MiB arena exercise.

## HTTP with identical settings

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Serial, 32 clients, session p95 | 8.366 → 8.432 (+0.8%) | 8.573 → 8.613 (+0.5%) | 14.074 → 11.896 (-15.5%) |
| Persistent, 1 client, session p95 | 0.497 → 0.505 (+1.6%) | 0.482 → 0.495 (+2.7%) | 1.286 → 1.448 (+12.5%) ⚠ |
| Persistent, 8 clients, session p95 | 1.758 → 1.789 (+1.8%) | 1.773 → 2.052 (+15.7%) ⚠ | 2.663 → 2.512 (-5.7%) |
| Persistent, 32 clients, session p95 | 5.609 → 5.842 (+4.2%) | 6.905 → 6.692 (-3.1%) | 3.513 → 6.972 (+98.5%) ⚠ |
| Persistent, 128 clients, session p95 | 18.917 → 18.750 (-0.9%) | 38.111 → 33.645 (-11.7%) | 15.579 → 24.639 (+58.2%) ⚠ |
| Persistent, 512 clients, session p95 | 1,244.368 → 1,260.892 (+1.3%) | 1,029.904 → 1,037.091 (+0.7%) | 144.276 → 159.867 (+10.8%) |
| Persistent, 32 clients, requests/s | 12,437 → 11,882 (-4.5%) | 9,047 → 9,533 (+5.4%) | 19,181 → 11,715 (-38.9%) |
| Streaming, 32 clients, session p95 | 6.337 → 6.308 (-0.5%) | 6.888 → 6.861 (-0.4%) | 13.299 → 8.893 (-33.1%) |
| TLS 1.3, 8 clients, session p95 | 10.748 → 10.424 (-3.0%) | 12.211 → 11.316 (-7.3%) | 8.946 → 10.111 (+13.0%) ⚠ |
| Vértice /health, 1 client, wall | 53.569 → 54.082 (+1.0%) | 1,113.298 → 1,267.381 (+13.8%) ⚠ | 70.900 → 70.888 (-0.0%) |
| Vértice /health, 8 clients, p95 | 3.656 → 3.571 (-2.3%) | 20.614 → 19.999 (-3.0%) | 3.757 → 3.329 (-11.4%) |
| Vértice /profile, 1 client, p95 | 0.382 → 0.397 (+3.7%) | 15.988 → 15.988 (-0.0%) | 0.937 → 0.899 (-4.1%) |

Both persistent servers use four I/O workers, a queue of 1,024 and a 10-second idle deadline. The handler and client are identical. This comparison exercises keep-alive. The new opt-in parallel handler API is covered by [service tests](../../../tests/services14.py). Each session includes connection setup and three requests. Throughput is the median of per-round rates. Vértice uses the default listener, 200 connections per round and 12 confirmation pairs.

Neither version exceeded the sustained RSS warning threshold on any runner after 9,216 requests. This short run cannot exclude slower leaks.

## Twelve additional pairs after a scale warning

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| persistent-8 · p95 session | — | 1.906 → 1.885 (-1.1%) | — |
| persistent-8 · per request | — | 0.113 → 0.112 (-0.8%) | — |
| persistent-8 · throughput | — | 8,820 → 8,893 (+0.8%) | — |
| native-maps · build | — | — | 237.672 → 7.071 (-97.0%) |
| native-maps · run | — | — | 6.403 → 7.406 (+15.7%) |
| persistent-1 · p95 session | — | — | 1.366 → 1.444 (+5.8%) |
| persistent-1 · per request | — | — | 0.552 → 0.583 (+5.7%) |
| persistent-1 · throughput | — | — | 1,813 → 1,720 (-5.1%) |
| persistent-32 · p95 session | — | — | 11.849 → 14.387 (+21.4%) |
| persistent-32 · per request | — | — | 0.147 → 0.188 (+27.7%) ⚠ |
| persistent-32 · throughput | — | — | 7,078 → 5,323 (-24.8%) |
| persistent-128 · p95 session | — | — | 26.959 → 31.310 (+16.1%) |
| persistent-128 · per request | — | — | 0.113 → 0.117 (+4.2%) |
| persistent-128 · throughput | — | — | 8,879 → 8,518 (-4.1%) |
| persistent-512 · p95 session | — | — | 160.402 → 159.391 (-0.6%) |
| persistent-512 · per request | — | — | 0.124 → 0.124 (-0.6%) |
| persistent-512 · throughput | — | — | 8,045 → 8,099 (+0.7%) |
| https-bearer-8 · p95 session | — | — | 12.215 → 9.689 (-20.7%) |
| https-bearer-8 · per request | — | — | 0.821 → 0.652 (-20.6%) |
| https-bearer-8 · throughput | — | — | 1,219 → 1,534 (+25.8%) |

A dash means the first round did not trigger a repeat for that workload on that platform. Additional rounds are reported separately. The CSV preserves every initial result.

## Slowdowns to investigate

- Clean compiler builds crossed the warning threshold on all three operating systems. The binary size increased on each one.
- macOS persistent HTTP at 32 clients repeated the time-per-request warning. The native map execution median was still higher in the repeat, with six of twelve pairs slower.
- Windows Vértice /health with one client repeated the wall-time warning. It did not recur in the balanced-order control. With eight clients the balanced control flagged p95, while the ordinary confirmation did not. Treat the Windows HTTP results as sensitive to ordering.

All flagged pairs are listed below, including those that did not repeat.

| Platform | Suite | Workload | Metric | Change | Slower pairs |
| --- | --- | --- | --- | ---: | ---: |
| linux | rebuild | compiler | build | +13.2% | 4/4 |
| windows | rebuild | compiler | build | +13.7% | 4/4 |
| windows | rust | primes | build | +12.3% | 5/6 |
| windows | api | /health x1 | wall | +30.9% | 3/4 |
| windows | api | /health x8 | wall | +49.6% | 3/4 |
| windows | api | /health x8 | p95 | +49.5% | 3/4 |
| windows | api | /profile x1 | wall | +52.0% | 3/4 |
| windows | api | /profile x8 | wall | +13.2% | 3/4 |
| windows | confirmation | /health x1 | wall | +13.8% | 9/12 |
| windows | balanced | /health x8 | p95 | +18.3% | 9/12 |
| macos | rebuild | compiler | build | +17.0% | 4/4 |
| macos | api | /health x32 | wall | +29.7% | 4/4 |
| macos | api | /health x32 | p95 | +26.6% | 4/4 |
| macos | api | /health x128 | wall | +21.6% | 4/4 |
| macos | api | /health x128 | p95 | +14.0% | 4/4 |
| macos | api | /profile x1 | wall | +17.2% | 4/4 |
| macos | api | /profile x1 | p95 | +18.2% | 4/4 |
| windows | scale | persistent-8 | p95_session | +15.7% | 4/4 |
| macos | scale | native-maps | run | +47.1% | 6/6 |
| macos | scale | persistent-1 | p95_session | +12.5% | 3/4 |
| macos | scale | persistent-1 | per_request | +17.3% | 3/4 |
| macos | scale | persistent-32 | p95_session | +98.5% | 4/4 |
| macos | scale | persistent-32 | per_request | +75.3% | 3/4 |
| macos | scale-repeat | persistent-32 | per_request | +27.7% | 9/12 |
| macos | scale | persistent-128 | p95_session | +58.2% | 4/4 |
| macos | scale | persistent-128 | per_request | +53.5% | 4/4 |
| macos | scale | persistent-512 | per_request | +15.6% | 3/4 |
| macos | scale | https-bearer-8 | p95_session | +13.0% | 3/4 |
| macos | scale | https-bearer-8 | per_request | +15.0% | 3/4 |

## Reproduce

Run from the repository root with Python 3.12. The verifier checks the manifest and per-file hashes, original sample counts, program outputs, HTTP payloads, compiler revisions, independent binary hashes and the generated CSV and Markdown.

```sh
python -X utf8 benchmarks/results/v1.4.0/verify.py
```

To recollect the same run, download the artifacts in [sources.json](sources.json) and their original GitHub API metadata as ID.zip and ID.json in a separate directory. The collector checks archive sizes, digests and compiler bytes before selecting reports.

```sh
python -X utf8 benchmarks/results/v1.4.0/verify.py --collect DIRECTORY --run 51128166737 --head e60c7d135e684fe6120c8ca552db5b67a47895d8 --merge 012b9f8ab4470d70b455aca62d5147b79d1961b8
```

See [scale methodology](../../scale.md) and [paired application benchmarks](../../README.md).

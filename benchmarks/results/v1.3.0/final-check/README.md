# Krygo 1.3.0 vs 1.2.0 — optimization retest

[PR #18](https://github.com/Personed/Krygo/pull/18) · [Actions run 50975612277](https://github.com/Personed/Krygo/actions/runs/50975612277) · [Measured head](https://github.com/Personed/Krygo/commit/e651a99f134bb1fdc2c5d9531421397eb0fc4618)

GitHub tested `0213d0392da2cb6a5b1169224c05422868b30b29` against [v1.2.0](https://github.com/Personed/Krygo/commit/323b0931ae3471d63bd474a03d38ae7375350856). The verifier checked 104 original files and produced [1,081 comparisons](comparison.csv). Independent builds matched on all three platforms.

Each cell gives the 1.2.0 and 1.3.0 medians from paired runs on the same machine. Lower times are better. For the monitored timings, ⚠ means a median slowdown of at least 10% with at least 75% of pairs slower. Smaller differences can still matter. Timings alone do not fail CI.

Clean builds measure the compiler itself. The C11 rows distinguish building the telemetry program from running it. Vértice uses fresh connections with default settings on both versions. The [scale tests](../../../scale.md) compare four opt-in I/O workers in 1.3 with the serial 1.2 listener.

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Clean compiler build (ms) | 5012.426 → 5416.674 (+8.1%) | 17489.149 → 16836.985 (-3.7%) | 9557.564 → 10733.173 (+12.3%) ⚠ |
| Check one edit in 50,000 functions (ms) | 7.122 → 6.221 (-12.7%) | 29.329 → 25.309 (-13.7%) | 24.858 → 15.085 (-39.3%) |
| Native lists, 30,000 entries (ms) | 10.757 → 6.004 (-44.2%) | 21.597 → 14.089 (-34.8%) | 8.150 → 5.144 (-36.9%) |
| Verify one million events (ms) | 130.144 → 62.526 (-52.0%) | 257.761 → 69.939 (-72.9%) | 163.527 → 65.000 (-60.3%) |
| C11 telemetry build (ms) | 154.389 → 170.392 (+10.4%) ⚠ | 257.346 → 281.685 (+9.5%) | 133.171 → 142.031 (+6.7%) |
| C11 rolling telemetry (ms) | 27.218 → 28.019 (+2.9%) | 39.024 → 39.225 (+0.5%) | 18.617 → 18.755 (+0.7%) |
| Vértice /health 1 client, wall, 12 pairs (ms) | 59.791 → 56.232 (-6.0%) | 709.766 → 756.063 (+6.5%) | 72.544 → 75.212 (+3.7%) |
| Vértice /health 1 client, p95, 12 pairs (ms) | 0.305 → 0.292 (-4.2%) | 15.932 → 15.930 (-0.0%) | 0.560 → 0.532 (-5.1%) |
| Persistent 1 client p95 (ms) | 0.428 → 0.528 (+23.5%) ⚠ | 0.926 → 0.826 (-10.8%) | 1.221 → 1.046 (-14.3%) |
| Persistent 8 clients p95 (ms) | 2.311 → 1.832 (-20.7%) | 4.482 → 4.655 (+3.9%) | 2.572 → 1.445 (-43.8%) |
| Persistent 32 clients p95 (ms) | 8.607 → 5.995 (-30.3%) | 17.598 → 14.112 (-19.8%) | 9.986 → 3.694 (-63.0%) |
| Streaming 32 clients p95 (ms) | 6.528 → 6.339 (-2.9%) | 9.570 → 10.820 (+13.1%) ⚠ | 4.272 → 4.009 (-6.2%) |

Clean compiler builds use four pairs with alternating order and fresh target directories. The candidate uses 16 codegen units for Krygo and keeps the existing dependency settings. Compare each result with the baseline on its own runner. The [previous run](../follow-up/README.md#compiler) used six units for Krygo and ran on separate machines.

## Compiler size and C11 memory

| Bytes | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Compiler | 1,633,104 → 1,825,472 (+11.8%) | 1,293,312 → 1,444,352 (+11.7%) | 1,447,872 → 1,619,536 (+11.9%) |
| Telemetry managed peak | 125,264 → 106,976 (-14.6%) | 125,264 → 106,976 (-14.6%) | 125,264 → 106,976 (-14.6%) |
| Telemetry reserved peak | 125,440 → 109,072 (-13.0%) | 125,440 → 109,072 (-13.0%) | 125,440 → 109,072 (-13.0%) |

## Focused confirmation

| Workload | Median time in ms | Slower pairs |
| --- | ---: | ---: |
| Linux C11 telemetry, independent 60 pairs | 23.964 → 23.883 (-0.3%) | 22/60 |
| Windows /health, initial 4 pairs | 568.925 → 723.986 (+27.3%) ⚠ | 4/4 |
| Windows /health, confirmation 12 pairs | 709.766 → 756.063 (+6.5%) | 5/12 |
| Windows /health, balanced 12 pairs | 734.378 → 694.964 (-5.4%) | 6/12 |
| Windows /health, socket phases, candidate | 707.072 → 739.666 (+4.6%) | 10/18 |
| Windows /health, identical baseline control | 707.072 → 760.069 (+7.5%) | 11/18 |
| Windows /health, 8 clients, initial p95 | 15.726 → 9.534 (-39.4%) | 1/4 |
| Windows /health, 8 clients, confirmation p95 | 15.213 → 22.310 (+46.7%) ⚠ | 10/12 |
| Windows /health, 8 clients, balanced p95 | 6.668 → 20.257 (+203.8%) | 7/12 |
| Windows /health, 8 clients, socket p95 | 12.825 → 17.084 (+33.2%) | 9/18 |
| Windows /health, 8 clients, control p95 | 12.825 → 16.279 (+26.9%) | 11/18 |

For each single-client Vértice measurement, the client opens 200 connections. The socket experiment runs all six launch orders three times each. Two launches run the identical 1.2.0 executable, exposing variation from the client, runner and TCP stack.

When interpreting Windows latency, compare the slower-pair counts and the identical-binary control alongside the median. The socket control measures run-to-run variation and does not correct the candidate times. The CSV also includes median absolute deviations for both versions.

## Warnings and repeat measurements

The table includes every flagged candidate timing. Each scale warning triggers a 12-pair retest. Vértice runs four initial and twelve confirmation pairs. Windows also varies the order of the servers at one and eight clients. The Linux telemetry repeat uses a second runner. A dash means there is no matching repeat for that row.

| Platform | Suite | Workload | Metric | Change | Slower pairs | Repeat |
| --- | --- | --- | --- | ---: | ---: | ---: |
| Linux | host | laps | build | +10.1% | 6/6 | — |
| Linux | host | list | build | +13.2% | 6/6 | — |
| Linux | host | gc | build | +10.4% | 6/6 | +10.4% (6/6) ⚠ |
| Linux | host | inspect | build | +13.9% | 6/6 | — |
| Linux | gc-repeat | gc | build | +10.4% | 6/6 | — |
| Windows | host | list | build | +14.8% | 6/6 | — |
| Windows | host | map | build | +50.1% | 5/6 | — |
| Windows | host | inspect | build | +10.4% | 6/6 | — |
| Windows | api | /health x1 | wall | +27.3% | 4/4 | +6.5% (5/12) |
| Windows | api | /profile x1 | wall | +19.6% | 4/4 | +13.3% (9/12) ⚠ |
| Windows | confirmation | /health x8 | p95 | +46.7% | 10/12 | +203.8% (7/12) |
| Windows | confirmation | /profile x1 | wall | +13.3% | 9/12 | -2.1% (4/12) |
| macOS | rebuild | compiler | build | +12.3% | 4/4 | — |
| macOS | rust | list | build | +15.1% | 5/6 | +0.1% (3/8) |
| macOS | host | laps | build | +21.3% | 6/6 | — |
| macOS | host | inspect | build | +12.2% | 5/6 | — |
| macOS | api | /health x8 | wall | +11.6% | 3/4 | -3.0% (6/12) |
| macOS | confirmation | /health x128 | wall | +13.7% | 9/12 | — |
| Linux | scale | persistent-1 | p95_session | +23.5% | 4/4 | +16.2% (12/12) ⚠ |
| Linux | scale-repeat | persistent-1 | p95_session | +16.2% | 12/12 | — |
| Linux | scale | persistent-1 | per_request | +16.5% | 3/4 | +15.5% (12/12) ⚠ |
| Linux | scale-repeat | persistent-1 | per_request | +15.5% | 12/12 | — |
| Windows | scale | streams-32 | p95_session | +13.1% | 3/4 | +11.5% (12/12) ⚠ |
| Windows | scale-repeat | streams-32 | p95_session | +11.5% | 12/12 | — |
| Windows | scale | streams-32 | per_request | +11.7% | 4/4 | +10.8% (12/12) ⚠ |
| Windows | scale-repeat | streams-32 | per_request | +10.8% | 12/12 | — |

## Raw results and reproduction

[All comparisons](comparison.csv) · [Linux](linux.zip) · [Windows](windows.zip) · [macOS](macos.zip) · [Source manifest](sources.json).

Run `python -X utf8 benchmarks/results/v1.3.0/final_check.py` to verify and regenerate in memory. Pass `--write` to refresh these generated tables. The source manifest maps each archived file to its original Actions artifact and digest.

Earlier comparisons cover the [initial candidate](../README.md) and [revised Windows scheduler](../follow-up/README.md). Separate local diagnostics isolate the [build profile](../profile-linux/README.md), [C11 collector](../collector-linux/README.md) and [HTTP handlers](../http-linux/README.md).

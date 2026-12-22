# Krygo 1.3.0 vs 1.2.0 — optimization retest

[PR #18](https://github.com/Personed/Krygo/pull/18) · [Actions run 50992956140](https://github.com/Personed/Krygo/actions/runs/50992956140) · [Measured head](https://github.com/Personed/Krygo/commit/e0533d66a67df79061c063a679a4893b81ba230b)

GitHub tested `38a3a49aa31bd59436137a321d6cad7d3f906299` against [v1.2.0](https://github.com/Personed/Krygo/commit/323b0931ae3471d63bd474a03d38ae7375350856). The verifier checked 104 original files and produced [1,084 comparisons](comparison.csv). Independent builds matched on all three platforms.

Each cell gives the 1.2.0 and 1.3.0 medians from paired runs on the same machine. Lower times are better. For the monitored timings, ⚠ means a median slowdown of at least 10% with at least 75% of pairs slower. Smaller differences can still matter. Timings alone do not fail CI.

Clean builds measure the compiler itself. The C11 rows distinguish building the telemetry program from running it. Vértice uses fresh connections with default settings on both versions. The [scale tests](../../../scale.md) compare four opt-in I/O workers in 1.3 with the serial 1.2 listener.

| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Clean compiler build (ms) | 5953.688 → 6500.554 (+9.2%) | 12965.689 → 14087.526 (+8.7%) | 10563.646 → 11463.863 (+8.5%) |
| Check one edit in 50,000 functions (ms) | 5.532 → 4.754 (-14.1%) | 16.876 → 15.981 (-5.3%) | 16.719 → 10.397 (-37.8%) |
| Native lists, 30,000 entries (ms) | 6.703 → 3.988 (-40.5%) | 15.962 → 10.031 (-37.2%) | 7.316 → 4.572 (-37.5%) |
| Verify one million events (ms) | 87.917 → 43.122 (-51.0%) | 193.863 → 53.589 (-72.4%) | 168.931 → 87.005 (-48.5%) |
| C11 telemetry build (ms) | 126.392 → 138.836 (+9.8%) | 226.073 → 246.087 (+8.9%) | 137.755 → 125.283 (-9.1%) |
| C11 rolling telemetry (ms) | 23.804 → 23.725 (-0.3%) | 33.389 → 32.642 (-2.2%) | 18.835 → 20.604 (+9.4%) |
| Vértice /health 1 client, wall, 12 pairs (ms) | 24.115 → 25.734 (+6.7%) | 489.413 → 632.427 (+29.2%) ⚠ | 72.488 → 73.296 (+1.1%) |
| Vértice /health 1 client, p95, 12 pairs (ms) | 0.134 → 0.139 (+4.3%) | 15.347 → 15.777 (+2.8%) | 0.510 → 0.613 (+20.2%) ⚠ |
| Vértice /health 8 clients, p95, 12 pairs (ms) | 1.665 → 1.706 (+2.5%) | 12.518 → 16.929 (+35.2%) | 3.439 → 3.379 (-1.8%) |
| Vértice /profile 1 client, wall, 12 pairs (ms) | 40.630 → 38.107 (-6.2%) | 628.030 → 585.148 (-6.8%) | 113.543 → 111.303 (-2.0%) |
| Persistent 1 client p95 (ms) | 0.234 → 0.215 (-8.1%) | 0.504 → 0.478 (-5.2%) | 0.620 → 0.697 (+12.5%) ⚠ |
| Persistent 8 clients p95 (ms) | 1.050 → 0.843 (-19.7%) | 2.487 → 2.378 (-4.4%) | 2.919 → 1.180 (-59.6%) |
| Persistent 32 clients p95 (ms) | 3.849 → 2.626 (-31.8%) | 9.373 → 8.207 (-12.4%) | 7.575 → 4.347 (-42.6%) |
| Streaming 32 clients p95 (ms) | 5.084 → 4.780 (-6.0%) | 6.079 → 7.551 (+24.2%) ⚠ | 6.306 → 5.531 (-12.3%) |

Clean compiler builds use four pairs with alternating order and fresh target directories. Krygo uses 16 codegen units on Linux and Windows. The Apple Silicon target uses six after [three macOS warnings](../clean-build/README.md). On macOS the clean reference build runs in a separate worktree outside the PR checkout. Compare each timing with its own baseline. Runner capacity and load can differ between runs.

## Compiler size and C11 memory

| Bytes | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Compiler | 1,633,104 → 1,825,472 (+11.8%) | 1,293,312 → 1,444,352 (+11.7%) | 1,447,872 → 1,596,960 (+10.3%) |
| Telemetry managed peak | 125,264 → 106,976 (-14.6%) | 125,264 → 106,976 (-14.6%) | 125,264 → 106,976 (-14.6%) |
| Telemetry reserved peak | 125,440 → 109,072 (-13.0%) | 125,440 → 109,072 (-13.0%) | 125,440 → 109,072 (-13.0%) |

## Focused confirmation

| Workload | Median time in ms | Slower pairs |
| --- | ---: | ---: |
| Linux C11 telemetry, independent 60 pairs | 23.843 → 23.822 (-0.1%) | 24/60 |
| Windows /health, initial 4 pairs | 457.098 → 521.029 (+14.0%) ⚠ | 3/4 |
| Windows /health, confirmation 12 pairs | 489.413 → 632.427 (+29.2%) ⚠ | 9/12 |
| Windows /health, balanced 12 pairs | 616.514 → 671.734 (+9.0%) | 8/12 |
| Windows /health, socket phases, candidate | 459.930 → 386.740 (-15.9%) | 4/18 |
| Windows /health, identical baseline control | 459.930 → 466.685 (+1.5%) | 8/18 |
| Windows /profile, confirmation 12 pairs | 628.030 → 585.148 (-6.8%) | 4/12 |
| Windows /profile, balanced 12 pairs | 635.533 → 661.584 (+4.1%) | 6/12 |
| Windows /health, 8 clients, initial p95 | 16.823 → 3.892 (-76.9%) | 2/4 |
| Windows /health, 8 clients, confirmation p95 | 12.518 → 16.929 (+35.2%) | 6/12 |
| Windows /health, 8 clients, balanced p95 | 16.760 → 15.999 (-4.5%) | 5/12 |
| Windows /health, 8 clients, socket p95 | 16.950 → 15.177 (-10.5%) | 7/18 |
| Windows /health, 8 clients, control p95 | 16.950 → 20.275 (+19.6%) | 11/18 |

For each single-client Vértice measurement, the client opens 200 connections. The socket experiment runs all six launch orders three times each. Two launches run the identical 1.2.0 executable, exposing variation from the client, runner and TCP stack.

When interpreting Windows latency, compare the slower-pair counts and the identical-binary control alongside the median. The socket control measures run-to-run variation and does not correct the candidate times. The CSV also includes median absolute deviations for both versions.

## Warnings and repeat measurements

The table includes every flagged candidate timing. Each scale warning triggers a 12-pair retest. Vértice runs four initial and twelve confirmation pairs. Windows also varies the order of the servers at one and eight clients. The Linux telemetry repeat uses a second runner. A dash means there is no matching repeat for that row.

| Platform | Suite | Workload | Metric | Change | Slower pairs | Repeat |
| --- | --- | --- | --- | ---: | ---: | ---: |
| Linux | host | laps | build | +10.2% | 6/6 | — |
| Linux | host | list | build | +11.8% | 6/6 | — |
| Linux | host | inspect | build | +13.2% | 6/6 | — |
| Linux | gc-repeat | gc | build | +10.2% | 5/6 | — |
| Windows | host | inspect | build | +11.4% | 6/6 | — |
| Windows | api | /health x1 | wall | +14.0% | 3/4 | +29.2% (9/12) ⚠ |
| Windows | confirmation | /health x1 | wall | +29.2% | 9/12 | +9.0% (8/12) |
| macOS | rust | laps | build | +10.8% | 5/6 | -2.3% (5/8) |
| macOS | rust | map | build | +20.8% | 5/6 | +5.4% (5/8) |
| macOS | host | race | build | +10.3% | 5/6 | — |
| macOS | host | inspect | build | +14.1% | 5/6 | — |
| macOS | native | fib | build | +10.2% | 5/6 | — |
| macOS | api | /health x8 | wall | +11.5% | 3/4 | +4.9% (7/12) |
| macOS | api | /health x128 | wall | +15.0% | 3/4 | +10.9% (8/12) |
| macOS | api | /profile x8 | p95 | +12.3% | 3/4 | +3.4% (8/12) |
| macOS | confirmation | /health x1 | p95 | +20.2% | 9/12 | — |
| macOS | confirmation | /health x128 | p95 | +10.3% | 9/12 | — |
| Windows | scale | persistent-128 | p95_session | +11.3% | 3/4 | +9.5% (11/12) |
| Windows | scale | streams-32 | p95_session | +24.2% | 4/4 | +2.6% (8/12) |
| Windows | scale | streams-32 | per_request | +14.4% | 4/4 | +2.7% (8/12) |
| macOS | scale | persistent-1 | p95_session | +12.5% | 4/4 | +28.6% (8/12) |
| macOS | scale | persistent-1 | per_request | +11.0% | 4/4 | +21.8% (6/12) |

## Raw results and reproduction

[All comparisons](comparison.csv) · [Linux](linux.zip) · [Windows](windows.zip) · [macOS](macos.zip) · [Source manifest](sources.json).

Run `python -X utf8 benchmarks/results/v1.3.0/final_check.py` to verify and regenerate in memory. Pass `--write` to refresh these generated tables. The source manifest maps each archived file to its original Actions artifact and digest.

Earlier comparisons cover the [initial candidate](../README.md), [revised Windows scheduler](../follow-up/README.md) and [16-unit build on all platforms](https://github.com/Personed/Krygo/blob/1fe4e561346eb5004a2aa892dbc5865004e28925/benchmarks/results/v1.3.0/final-check/README.md). Separate local diagnostics isolate the [build profile](../profile-linux/README.md), [C11 collector](../collector-linux/README.md) and [HTTP handlers](../http-linux/README.md).

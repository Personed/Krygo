# Krygo 1.1.0 performance update

[PR #16](https://github.com/Personed/Krygo/pull/16) · [Measured commit](https://github.com/Personed/Krygo/commit/5dc627fc021d05fa3e9189125dee16c3c31b3161) · [CI](https://github.com/Personed/Krygo/actions/runs/50686344465) · [Final CSV](comparison.csv) · [Sources](sources.json) · [Previous PR results](../v1.1.0/README.md)

**The check cache shrank by 92.1% on the 24-package project and 93.1% on the large module** relative to the first candidate. The two caches now occupy 22,930 and 16,318 bytes. Both remain larger than the 9,083-byte cache in v1.0.2, which tracks changes at file level.

Against v1.0.2, **clean compiler builds took 36.7% less time on Linux, 29.1% less on Windows and 34.0% less on macOS**. Compiler binaries grew by 45.5%, 37.6% and 35.5%, respectively. Cold cache creation and checking a public rename were faster on all three runners.

On the same local Linux x86-64 host, the median clean build dropped from **12.91 s to 4.41 s** compared with the previous PR revision. That saves 65.8% of the build time. The compiler executable grew by 19.8%. The median time for a public rename dropped by 26.6%. Checking an unsaved buffer took 44.5% less time and an unchanged check took 3.5% longer on the distributed project.

In the final hosted run, **all 180 paired large-module edits finished faster** than in v1.0.2. The median fell by 74.9% on Linux, 42.2% on Windows and 45.9% on macOS. The HTTP health handler used 17 allocations per request, down from 31.

**Windows still needs attention.** With one client on the health route, median elapsed time for 200 requests increased 29.5% in the four-round test. It increased 22.5% in the 12-round confirmation, from 560.7 to 686.9 ms, with eight slower pairs. The median per-round p95 changed by +0.2%. The same-version control changed by +7.8% in elapsed time with five slower pairs. The longer candidate comparison misses the nine-pair warning threshold, but the time difference remains material. The control cannot establish its cause.

Two program build warnings varied between suites. Windows Fibonacci took 24.1% longer in the [focused run](windows/stable/programs/summary.md), compared with +0.3% in the [main Rust suite](windows/rust/summary.md) and +0.8% in its [repeat](windows/repeat/summary.md). The macOS UTF-8 build measured +13.0% in the [main suite](macos/rust/summary.md) and +0.3% in its [repeat](macos/repeat/summary.md). The previous macOS list and strings warnings did not recur in the final run.

## How to read the results

- The trend table compares each revision with its own v1.0.2 control. Different runner speeds make direct comparisons between unrelated CI jobs unreliable.
- The direct Linux comparison uses the previous PR revision as its baseline. The detailed platform tables compare the final compiler with v1.0.2. The HTTP confirmation shows all three stages of the optimization.
- Compiler build time measures a fresh offline release build. Program build time includes the selected backend. Process time includes launch and execution. Cache bytes count the check entries on disk.
- The CSV files contain medians, median absolute deviations, sample counts, winning pairs for time or throughput and the relative path to each input. Each run has 595 hosted comparisons. The initial and final files each include 35 additional comparisons marked as local Linux. The longer HTTP confirmations are separate.

<!-- measurements -->

## Changes across three paired runs

Read each cell from left to right. The first value comes from the [previous PR results](../v1.1.0/README.md). The next two show the [initial optimization](initial/comparison.csv) and the [final compiler](comparison.csv). All three percentages compare each candidate with v1.0.2 on the same runner. Negative times are faster. Different runs used different machines.

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Clean compiler build | +54.1% → -36.7% → -36.7% | +56.7% → -32.1% → -29.1% | +38.7% → -35.3% → -34.0% |
| Compiler bytes | +21.4% → +45.5% → +45.5% | +19.8% → +37.6% → +37.6% | +18.3% → +35.5% → +35.5% |
| Cold cache | +15.5% → -2.3% → -2.2% | +2.9% → -12.0% → -13.0% | +8.7% → -9.0% → -10.6% |
| Public rename | +21.0% → -7.8% → -8.2% | +1.0% → -17.4% → -18.1% | +18.4% → -21.9% → -21.3% |
| Edit a leaf | -41.2% → -61.7% → -62.1% | -24.1% → -30.4% → -28.3% | -24.4% → -39.9% → -37.6% |
| Edit the root in memory | -14.9% → -56.6% → -57.2% | -11.6% → -26.6% → -27.3% | -14.4% → -37.0% → -33.2% |
| Edit a large module | -63.7% → -73.5% → -74.9% | -37.1% → -44.4% → -42.2% | -30.9% → -44.4% → -45.9% |
| Build strings · Rust | 0.0% → +0.1% → -0.2% | +0.8% → -1.2% → +6.9% | +17.5% → +4.3% → -2.6% |
| Build list · Rust repeat | -0.4% → 0.0% → -0.3% | -1.3% → +0.1% → -4.5% | +25.0% → -1.5% → -0.2% |
| Health p95 · 1 client | -7.4% → +2.5% → -1.5% | +92.4% → -10.3% → +7.4% | +7.7% → +41.3% → +5.6% |
| Health p95 · 8 clients | +4.0% → -0.5% → +1.4% | +249.4% → -27.7% → -32.8% | -4.8% → -6.5% → -0.1% |

## Direct comparison with the previous PR revision

Both versions ran on one Linux x86-64 host. The [clean build](supplement/rebuild.json) uses four alternating pairs after a warm-up. The [distributed project](supplement/pr-tools.json) uses 40 pairs and the [large module](supplement/pr-edits.json) uses 60. Times are medians from separate processes. This section uses the previous PR revision as its baseline.

| Workload | Pairs | 6279e03 → 5dc627f |
| --- | ---: | ---: |
| Clean compiler build (s) | 4 | 12.906 → 4.412 (-65.8%) |
| 24 packages cache (bytes) | 1 | 289,412 → 22,930 (-92.1%) |
| 24 packages · `info` (ms) | 40 | 0.757 → 0.785 (+3.8%) |
| 24 packages · `check` (ms) | 40 | 4.836 → 3.997 (-17.4%) |
| 24 packages · `cold` (ms) | 40 | 5.832 → 4.905 (-15.9%) |
| 24 packages · `unchanged` (ms) | 40 | 0.963 → 0.997 (+3.5%) |
| 24 packages · `edited` (ms) | 40 | 1.637 → 1.101 (-32.7%) |
| 24 packages · `last` (ms) | 40 | 1.647 → 1.179 (-28.4%) |
| 24 packages · `buffer` (ms) | 40 | 2.377 → 1.318 (-44.5%) |
| 24 packages · `multiple` (ms) | 40 | 1.617 → 1.132 (-30.0%) |
| 24 packages · `interface` (ms) | 40 | 6.425 → 4.715 (-26.6%) |
| 24 packages · `symbols` (ms) | 40 | 4.818 → 4.693 (-2.6%) |
| 24 packages · `tree` (ms) | 40 | 0.745 → 0.766 (+2.8%) |
| Large module cache (bytes) | 1 | 237,892 → 16,318 (-93.1%) |
| Large module · `check` (ms) | 60 | 5.007 → 4.481 (-10.5%) |
| Large module · `unchanged` (ms) | 60 | 0.919 → 0.956 (+4.1%) |
| Large module · `edited` (ms) | 60 | 1.771 → 1.285 (-27.4%) |

## Editing a large module

Median elapsed milliseconds per fresh CLI process. The edited module contains 1,936 of 2,304 scoring functions. Each version used its own incremental cache. The first two pairs were discarded before collecting 60 pairs.

| Platform | No cache | Unchanged | One function edited | Faster edits | Cache bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Linux](linux/edits.json) | 10.327 → 9.591 (-7.1%) | 1.880 → 1.795 (-4.5%) | 10.123 → 2.542 (-74.9%) | 60/60 | 9,083 → 16,318 |
| [Windows](windows/edits.json) | 29.105 → 24.431 (-16.1%) | 16.796 → 14.969 (-10.9%) | 31.103 → 17.991 (-42.2%) | 60/60 | 9,083 → 16,318 |
| [macOS](macos/edits.json) | 10.522 → 8.470 (-19.5%) | 6.160 → 4.792 (-22.2%) | 13.657 → 7.390 (-45.9%) | 60/60 | 9,083 → 16,318 |

The separate [Linux repeat](linux/local/edits.json) recorded 4.753 → 1.332 (-72.0%) ms for the same edit. It is excluded from the hosted totals.

## Checking a distributed project

Median milliseconds for 20 pairs on 24 packages with 96 helpers each. Cold creates a new cache. Edited and last change different leaf modules. Buffer changes the root in memory. Multiple changes both leaves. Interface renames an exported function.

| Command | [Linux](linux/tools/summary.md) | [Windows](windows/tools/summary.md) | [macOS](macos/tools/summary.md) |
| --- | ---: | ---: | ---: |
| `info` | 1.294 → 1.299 (+0.4%) | 12.529 → 12.466 (-0.5%) | 4.380 → 4.549 (+3.9%) |
| `check` | 9.161 → 8.448 (-7.8%) | 26.500 → 21.980 (-17.1%) | 10.786 → 8.592 (-20.3%) |
| `cold` | 9.729 → 9.518 (-2.2%) | 30.806 → 26.790 (-13.0%) | 12.001 → 10.732 (-10.6%) |
| `unchanged` | 1.869 → 1.745 (-6.6%) | 15.617 → 13.717 (-12.2%) | 5.632 → 4.263 (-24.3%) |
| `edited` | 6.081 → 2.304 (-62.1%) | 23.402 → 16.786 (-28.3%) | 9.769 → 6.095 (-37.6%) |
| `last` | 6.138 → 2.354 (-61.6%) | 23.642 → 16.892 (-28.6%) | 8.642 → 5.827 (-32.6%) |
| `buffer` | 6.053 → 2.592 (-57.2%) | 23.758 → 17.279 (-27.3%) | 8.633 → 5.768 (-33.2%) |
| `multiple` | 6.115 → 2.270 (-62.9%) | 23.494 → 16.778 (-28.6%) | 8.723 → 5.378 (-38.4%) |
| `interface` | 9.946 → 9.134 (-8.2%) | 30.943 → 25.328 (-18.1%) | 11.646 → 9.167 (-21.3%) |
| `symbols` | 9.722 → 9.166 (-5.7%) | 27.089 → 23.247 (-14.2%) | 9.872 → 8.407 (-14.8%) |
| `tree` | 1.178 → 1.178 (0.0%) | 9.468 → 9.285 (-1.9%) | 3.771 → 3.800 (+0.8%) |

## Compiler cost

Four clean offline release builds per version, after a warm-up. The cache column refers to the distributed project. The binary is the compiler itself.

| Platform | Clean build (s) | Compiler (KiB) | Cache (bytes) |
| --- | ---: | ---: | ---: |
| [Linux](linux/rebuild.json) | 10.38 → 6.57 (-36.7%) | 1,136.0 → 1,652.9 (+45.5%) | 9,083 → 22,930 |
| [Windows](windows/rebuild.json) | 15.86 → 11.25 (-29.1%) | 984.0 → 1,354.0 (+37.6%) | 9,083 → 22,930 |
| [macOS](macos/rebuild.json) | 19.88 → 13.13 (-34.0%) | 977.1 → 1,323.7 (+35.5%) | 9,083 → 22,930 |

## Generated programs

Each cell is the median of the per-program percentage changes for build time and process time, in that order. The two Rust runs used different runners. The first used 6 builds and 20 launches per program, the repeat used 8 and 40. C11 and direct native used 6 and 20.

| Platform | Rust (10) | Rust repeat (10) | C11 (10) | Direct native (4) |
| --- | ---: | ---: | ---: | ---: |
| Linux | [+0.1% / -0.1%](linux/rust/summary.md) | [-0.1% / -0.1%](linux/repeat/summary.md) | [+0.2% / +0.1%](linux/host/summary.md) | [+3.6% / +0.1%](linux/native/summary.md) |
| Windows | [+0.7% / -0.2%](windows/rust/summary.md) | [0.0% / -0.2%](windows/repeat/summary.md) | [-0.3% / -0.1%](windows/host/summary.md) | [+2.1% / 0.0%](windows/native/summary.md) |
| macOS | [-2.0% / -0.1%](macos/rust/summary.md) | [-0.4% / -2.4%](macos/repeat/summary.md) | [-2.4% / -1.2%](macos/host/summary.md) | [-11.3% / +1.0%](macos/native/summary.md) |

Selected Rust process times in milliseconds. Both list programs use 2,097,152 entries and 40 pairs. The Vértice CLI plays 180 seasons and 720 races. The last column is an independent 40-pair repeat of that championship.

| Platform | List update and sum | Inspect | Vértice (20) | Vértice (40) |
| --- | ---: | ---: | ---: | ---: |
| Linux | 3.753 → 3.750 (-0.1%) | 1.577 → 1.580 (+0.2%) | 79.408 → 80.133 (+0.9%) | 68.371 → 66.982 (-2.0%) |
| Windows | 9.190 → 9.280 (+1.0%) | 6.921 → 6.925 (+0.1%) | 159.780 → 160.001 (+0.1%) | 125.307 → 124.598 (-0.6%) |
| macOS | 14.060 → 13.738 (-2.3%) | 10.335 → 9.972 (-3.5%) | 70.843 → 70.366 (-0.7%) | 110.831 → 114.937 (+3.7%) |

## Vértice HTTP

Four alternating rounds per version. Each row uses the median of four per-round metrics. Higher throughput is better. The latency columns are in milliseconds. These short, local HTTP runs are sensitive to scheduling.

| Platform | Route × clients | Requests/s | p50 | p95 | p99 |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Linux](linux/api.json) | `/health` × 1 | 3,442 → 3,515 (+2.1%) | 0.256 → 0.254 (-0.8%) | 0.299 → 0.295 (-1.5%) | 0.308 → 0.313 (+1.5%) |
| [Linux](linux/api.json) | `/health` × 8 | 3,215 → 3,218 (+0.1%) | 2.295 → 2.299 (+0.2%) | 3.598 → 3.647 (+1.4%) | 4.215 → 4.236 (+0.5%) |
| [Linux](linux/api.json) | `/profile` × 1 | 2,189 → 2,094 (-4.3%) | 0.426 → 0.451 (+5.9%) | 0.472 → 0.477 (+1.2%) | 0.498 → 0.491 (-1.3%) |
| [Linux](linux/api.json) | `/profile` × 8 | 3,044 → 3,019 (-0.8%) | 2.449 → 2.445 (-0.2%) | 3.503 → 3.480 (-0.7%) | 3.874 → 4.407 (+13.8%) |
| [Windows](windows/api.json) | `/health` × 1 | 537 → 414 (-22.9%) | 0.497 → 0.496 (-0.1%) | 14.786 → 15.885 (+7.4%) | 20.524 → 22.676 (+10.5%) |
| [Windows](windows/api.json) | `/health` × 8 | 1,519 → 1,856 (+22.2%) | 3.362 → 3.272 (-2.7%) | 18.861 → 12.669 (-32.8%) | 22.579 → 19.676 (-12.9%) |
| [Windows](windows/api.json) | `/profile` × 1 | 351 → 393 (+12.0%) | 0.985 → 0.971 (-1.5%) | 15.984 → 15.811 (-1.1%) | 23.417 → 24.242 (+3.5%) |
| [Windows](windows/api.json) | `/profile` × 8 | 574 → 537 (-6.4%) | 15.059 → 15.300 (+1.6%) | 26.328 → 26.792 (+1.8%) | 26.793 → 27.340 (+2.0%) |
| [macOS](macos/api.json) | `/health` × 1 | 2,612 → 2,269 (-13.1%) | 0.325 → 0.317 (-2.4%) | 0.692 → 0.731 (+5.6%) | 1.063 → 1.548 (+45.6%) |
| [macOS](macos/api.json) | `/health` × 8 | 3,483 → 3,503 (+0.6%) | 1.958 → 1.829 (-6.6%) | 4.161 → 4.157 (-0.1%) | 5.100 → 5.277 (+3.5%) |
| [macOS](macos/api.json) | `/profile` × 1 | 1,383 → 1,908 (+38.0%) | 0.472 → 0.449 (-5.0%) | 1.677 → 0.955 (-43.1%) | 2.434 → 1.666 (-31.6%) |
| [macOS](macos/api.json) | `/profile` × 8 | 2,100 → 3,450 (+64.3%) | 3.208 → 2.130 (-33.6%) | 6.835 → 3.866 (-43.4%) | 8.910 → 4.594 (-48.4%) |

Time to the first successful health response includes startup. Allocation counts come from separate instrumented processes with 16 samples per route. RSS is measured after each eight-client profile round and includes the runtime.

| Platform | Startup (ms) | Health allocations | Profile allocations | Profile RSS (MiB) |
| --- | ---: | ---: | ---: | ---: |
| Linux | 1.598 → 1.558 (-2.5%) | 31 → 17 (-45.2%) | 2,493 → 2,478 (-0.6%) | 2.55 → 2.54 (-0.3%) |
| Windows | 20.225 → 17.985 (-11.1%) | 31 → 17 (-45.2%) | 2,514 → 2,499 (-0.6%) | 4.56 → 4.54 (-0.5%) |
| macOS | 13.398 → 13.296 (-0.8%) | 31 → 17 (-45.2%) | 2,493 → 2,478 (-0.6%) | 2.27 → 2.26 (-0.7%) |

## Checking HTTP latency and throughput

Three separate 12-round measurements used 200 fresh connections per route and concurrency in each round. Each percentage compares the respective compiler against v1.0.2 on that runner. The [first measurement](repeat/confirmation/sources.json) preceded the small-response change. The [trial](trial/confirmation/sources.json) included TCP_NODELAY on Windows. The final version closes each plain connection after its last write and keeps default socket options. Raw elapsed times belong to different hosts. The last column counts the final pairs with slower wall time and slower p95, in that order.

| Platform | Route × clients | Earlier wall / p95 | Trial wall / p95 | Final wall / p95 | Final p95 (ms) | Slower pairs out of 12 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| [Linux](confirmation/linux/api.json) | /health × 1 | -2.6% / -2.6% | -2.5% / -4.1% | -5.4% / -4.6% | 0.307 → 0.293 | 5 / 4 |
| [Linux](confirmation/linux/api.json) | /health × 8 | +0.1% / -0.3% | -0.5% / +0.6% | -0.8% / -1.0% | 3.644 → 3.607 | 2 / 4 |
| [Linux](confirmation/linux/api.json) | /profile × 1 | -0.8% / -2.9% | +0.9% / -0.5% | +2.0% / -0.9% | 0.482 → 0.478 | 6 / 6 |
| [Linux](confirmation/linux/api.json) | /profile × 8 | -0.6% / +1.9% | -0.4% / +1.4% | +0.1% / -1.8% | 3.560 → 3.496 | 4 / 5 |
| [Windows](confirmation/windows/api.json) | /health × 1 | +24.8% / +1.3% | +56.8% / +3.1% | +22.5% / +0.2% | 15.882 → 15.914 | 8 / 7 |
| [Windows](confirmation/windows/api.json) | /health × 8 | -10.6% / -12.2% | -11.7% / -14.2% | +8.0% / -2.2% | 22.096 → 21.607 | 6 / 8 |
| [Windows](confirmation/windows/api.json) | /profile × 1 | +10.8% / -7.7% | -4.4% / -1.8% | -4.4% / +2.4% | 17.098 → 17.512 | 7 / 5 |
| [Windows](confirmation/windows/api.json) | /profile × 8 | +1.2% / +2.0% | -7.0% / +0.8% | -4.9% / -0.1% | 26.743 → 26.722 | 2 / 6 |
| [macOS](confirmation/macos/api.json) | /health × 1 | +1.1% / +6.4% | -8.8% / -0.9% | -8.6% / -5.3% | 0.434 → 0.410 | 4 / 4 |
| [macOS](confirmation/macos/api.json) | /health × 8 | +1.5% / +3.3% | -8.2% / -6.4% | -6.7% / -4.1% | 3.311 → 3.174 | 6 / 7 |
| [macOS](confirmation/macos/api.json) | /profile × 1 | -0.8% / +3.6% | -2.4% / +1.0% | -10.5% / -9.4% | 0.833 → 0.755 | 3 / 3 |
| [macOS](confirmation/macos/api.json) | /profile × 8 | -2.7% / +1.1% | -13.2% / -25.6% | -3.3% / +4.2% | 3.146 → 3.279 | 4 / 6 |

### Windows control

The [same v1.0.2 compiler](control/api.json) produced both servers for this additional 12-round run. The differences measure variability between two fresh builds and client sessions. They are excluded from all candidate comparisons.

| Route × clients | Wall time (ms) | p95 (ms) |
| --- | ---: | ---: |
| /health × 1 | 518.123 → 558.404 (+7.8%) | 15.841 → 15.879 (+0.2%) |
| /health × 8 | 156.437 → 142.889 (-8.7%) | 19.494 → 19.217 (-1.4%) |
| /profile × 1 | 578.487 → 579.537 (+0.2%) | 15.900 → 15.823 (-0.5%) |
| /profile × 8 | 356.130 → 363.796 (+2.2%) | 26.504 → 26.245 (-1.0%) |

### Local Linux confirmation

The separate Linux run used 16 rounds of 500 requests per case and skipped Go. Its [raw samples](supplement/) are split into four consecutive blocks. These rows use v1.0.2 as the baseline.

| Local Linux | Wall time | p95 (ms) | Slower p95 pairs |
| --- | ---: | ---: | ---: |
| /health × 1 | +3.2% | 0.101 → 0.098 (-2.8%) | 6/16 |
| /health × 8 | -1.2% | 2.162 → 2.174 (+0.5%) | 9/16 |
| /profile × 1 | -0.1% | 0.185 → 0.192 (+3.9%) | 10/16 |
| /profile × 8 | -3.0% | 2.087 → 2.029 (-2.7%) | 11/16 |

## Regression detector

The [unchanged rule](../../regressions.py) reports a median slowdown of at least 10% when at least 75% of the pairs are slower. It covers CLI timings, generated program builds and execution, HTTP wall time and p95. Compiler build time, footprint and cache sizes are reported separately.

### Final

- **Linux** No warnings.
- **Linux 12-round HTTP** No warnings.
- **Windows** `/health 1 client wall_ns +29.5% (4/4 slower)`, `stable/programs fib build_ns +24.1% (5/6 slower)`
- **Windows 12-round HTTP** No warnings.
- **macOS** `rust utf8 build_ns +13.0% (5/6 slower)`
- **macOS 12-round HTTP** No warnings.
- **Windows control with v1.0.2 on both sides** No warnings.
- **Local Linux, four rounds and edits** `/health 1 client p95_ns +27.5% (4/4 slower)`
- **Local Linux, 16-round HTTP** No warnings.

### Windows socket trial and header change

- **Linux** No warnings.
- **Linux 12-round HTTP** No warnings.
- **Windows** `/health 1 client wall_ns +47.2% (4/4 slower)`, `/health 8 clients wall_ns +34.7% (4/4 slower)`, `/health 8 clients p95_ns +282.3% (3/4 slower)`
- **Windows 12-round HTTP** `/health 1 client wall_ns +56.8% (11/12 slower)`
- **macOS** `host gc build_ns +11.9% (5/6 slower)`, `rust fib run_ns +20.1% (15/20 slower)`, `rust laps build_ns +17.2% (5/6 slower)`, `rust list build_ns +11.4% (5/6 slower)`
- **macOS 12-round HTTP** No warnings.

### Initial

- **Linux** No warnings.
- **Windows** `/profile 8 clients p95_ns +33.4% (4/4 slower)`
- **macOS** `/health 1 client wall_ns +37.3% (3/4 slower)`, `/health 1 client p95_ns +41.3% (3/4 slower)`
- **Local Linux, four rounds and edits** `/health 1 client wall_ns +25.7% (3/4 slower)`, `/health 1 client p95_ns +20.8% (3/4 slower)`, `/health 8 clients p95_ns +14.5% (3/4 slower)`
- **Local Linux, 16-round HTTP** No warnings.

### Repeat before the HTTP adjustment

- **Linux** No warnings.
- **Linux 12-round HTTP** No warnings.
- **Windows** No warnings.
- **Windows 12-round HTTP** `/health 1 client wall_ns +24.8% (10/12 slower)`
- **macOS** `native race build_ns +10.2% (5/6 slower)`, `repeat inspect build_ns +11.9% (7/8 slower)`, `rust race build_ns +14.1% (6/6 slower)`, `rust strings build_ns +10.4% (5/6 slower)`
- **macOS 12-round HTTP** No warnings.

<!-- /measurements -->

## What changed

The check cache stores the list of source files, compressed source ranges and SHA-256 fingerprints. Large modules group bodies by row and column. An intersection of changed groups is checked even if it could be a false positive. A signature change invalidates reverse imports. When the checker cannot establish that an edit is local, it uses the normal diagnostic path. A simple return over literals and parameters can reuse the same operator rules without building a second expression tree.

The compiler's release build uses optimization level 2, 16 code generation units and no LTO. The compiler no longer links the serialization stack used by the first candidate. The backend flags for generated programs are unchanged. The HTTP server reuses validated headers on live connections and parses the saved frame during replay. The final change avoids a set allocation for a single response header and closes a plain connection after the last write, saving a separate half-close. TLS still sends a close notification and flushes before shutdown. The Windows TCP_NODELAY trial still showed a longer elapsed time in the single-client health test, so the final build uses the original socket options. All headers still undergo validation, including reserved names and case-insensitive duplicates.

## Correctness and provenance

- The [original edit stream](../v1.1.0/check_edits.py) matched all 400 project states. The [additional stream](check_cache.py) matched another 896 states, including edits across compressed runs, simultaneous changes, unknown names, ambiguity, nested blocks, UTF-8 comments and error recovery. The 1,296 states included 512 valid and 784 invalid projects. Each state compared a fresh v1.0.2 check with a fresh candidate check and two incremental checks.
- The [replay comparison](../builds-and-runtime/replay.py) matched 8,192 events in both directions and rejected five malformed recordings. The native HTTP tests split the frame delimiter and a UTF-8 character across writes and verify offline replay.
- The baseline was [v1.0.2](https://github.com/Personed/Krygo/commit/f2095de4580f72f5a2ef22f4431d3105113908b9). The [initial run](initial/sources.json) tested [a829882](https://github.com/Personed/Krygo/commit/a829882e0a8cf9b6b6f4d853e0dd47bbc0089399) at test merge `f334d65144823142ce26b0e6b080dbb4ba3693bc`. The [repeat](repeat/sources.json) tested [1974bd4](https://github.com/Personed/Krygo/commit/1974bd49ce475718904a8f6a4dcd82a2ae9729cb) at test merge `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`. The only change between those commits added an HTTP confirmation to the workflow. Both runs produced identical compiler hashes per platform.
- The [final run](sources.json) tested [5dc627f](https://github.com/Personed/Krygo/commit/5dc627fc021d05fa3e9189125dee16c3c31b3161) at test merge `8d1573809507038b6492637fea609d247887dcd8` after simplifying connection shutdown. The extra HTTP step ran for the measurements and was then removed to keep the normal CI duration.
- The [socket trial](trial/comparison.csv) tested [3371a88](https://github.com/Personed/Krygo/commit/3371a887c81a9ae956cfed9dc9710d44b4c34892) in [run 50685580071](https://github.com/Personed/Krygo/actions/runs/50685580071). Its [manifest](trial/sources.json) and [12-round results](trial/confirmation/sources.json) remain available. The [Windows control](control/source.json) used v1.0.2 on both sides in the final run.
- The [initial CSV](initial/comparison.csv) and [repeat CSV](repeat/comparison.csv) preserve the measurements before that adjustment. See [run 50684587313](https://github.com/Personed/Krygo/actions/runs/50684587313) and [run 50684959646](https://github.com/Personed/Krygo/actions/runs/50684959646).
- Each manifest names the Actions artifacts, SHA-256 digests of the downloaded ZIP files, members and the SHA-256 digests of the archived files after LF normalization. The [earlier](repeat/confirmation/sources.json) and [final](confirmation/sources.json) 12-round confirmations are additional members of the respective scenario archives. Local data have separate [initial](initial/supplement/checksums.json) and [final](supplement/checksums.json) checksums.
- The API benchmark opens a new loopback connection per request, performs 16 warm-ups per case, checks response bytes, and alternates the order of the processes. The [Vértice handler](../../../examples/vertice/api.kg) returns the same health payload and a profile after four commands. The client includes connection setup and scheduling in its timings. Rust, Go, Node.js and Python controls accompany both hosted runs. Local runs omit Go. The allocation counts come from separate instrumented processes.

## Reproduce

Use Python 3.12 and the [CI toolchain](../../../.github/workflows/ci.yml). Verify the archived tables and all four CSV files from the repository root. Use the optional `--write` flag only to regenerate derived files.

```sh
python3 -X utf8 benchmarks/results/v1.1.0/verify.py
python3 -X utf8 benchmarks/results/v1.1.0-perf/verify.py
```

Use clean worktrees. The [full benchmark commands](../v1.1.0/README.md#evidence-and-reproduction) apply to the current compiler with the same fixture sizes, alternating order and stable reference. The confirmation used the existing API command with 12 rounds and 200 samples. Add the executable suffix on Windows.

```sh
git worktree add --detach ../krygo-stable f2095de4580f72f5a2ef22f4431d3105113908b9
git worktree add --detach ../krygo-pr-before 6279e031013eae0ef01803f83adefe657fb88bdc
git worktree add --detach ../krygo-pr-after 5dc627fc021d05fa3e9189125dee16c3c31b3161
for dir in ../krygo-stable ../krygo-pr-before ../krygo-pr-after; do
  cargo build --locked --release --manifest-path "$dir/Cargo.toml"
done
old=../krygo-stable/target/release/krygo
prior=../krygo-pr-before/target/release/krygo
new=../krygo-pr-after/target/release/krygo
mkdir -p target/confirmation
python3 -m pip install psutil==7.1.3
python3 -X utf8 benchmarks/results/v1.1.0/check_edits.py "$old" "$new"
python3 -X utf8 benchmarks/results/v1.1.0-perf/check_cache.py "$old" "$new"
python3 -X utf8 benchmarks/results/builds-and-runtime/replay.py "$old" "$new"
python3 -X utf8 benchmarks/api/run.py "$old" "$new" target/confirmation/api.json --rounds 12 --samples 200
python3 benchmarks/regressions.py target/confirmation
# Additional Windows control in the final run
python3 -X utf8 benchmarks/api/run.py "$old" "$old" target/control/api.json --rounds 12 --samples 200
python3 -X utf8 benchmarks/api/run.py "$old" "$new" target/local/api.json --skip-go --rounds 16 --samples 500
python3 benchmarks/results/incremental/rebuild.py ../krygo-pr-before ../krygo-pr-after
python3 benchmarks/edits.py "$prior" "$new" target/pr-edits.json
python3 - "$prior" "$new" <<'PYTHON'
import json, sys, tempfile
from pathlib import Path
sys.path.insert(0, "benchmarks")
from compare_tools import compare
with tempfile.TemporaryDirectory() as d:
    compilers = dict(before=Path(sys.argv[1]).resolve(), after=Path(sys.argv[2]).resolve())
    result = compare(Path(d), compilers, dict(samples=40))
Path("target/pr-tools.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
PYTHON
```

The direct 24-package comparison calls `compare_tools.compare` with the previous and current release binaries, a fresh temporary directory and 40 samples. It uses the same fixture and edit sequence as the hosted 20-pair test.

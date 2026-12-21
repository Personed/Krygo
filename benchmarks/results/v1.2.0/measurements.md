# Paired measurements

[Interpretation](README.md) · [CSV](comparison.csv) · [Archive manifest](sources.json)

Each cell reads from 1.1.0 to the 1.2.0 candidate. Times are in milliseconds unless marked otherwise. Lower times are faster. Each percentage compares two medians on the same runner.

## Compiler and project checks

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Clean compiler build | 8,031.313 → 8,191.352 (+2.0%) | 10,281.526 → 10,370.976 (+0.9%) | 11,782.233 → 11,483.720 (-2.5%) |
| Compiler bytes | 1,709,592 → 1,633,608 (-4.4%) | 1,401,344 → 1,289,728 (-8.0%) | 1,372,496 → 1,431,856 (+4.3%) |
| Check 2,304 functions | 7.646 → 7.937 (+3.8%) | 18.049 → 18.135 (+0.5%) | 9.045 → 8.966 (-0.9%) |
| Unchanged graph | 1.459 → 1.507 (+3.2%) | 9.646 → 9.697 (+0.5%) | 4.442 → 4.604 (+3.6%) |
| Edit one function | 2.141 → 2.170 (+1.4%) | 12.494 → 12.489 (0.0%) | 5.847 → 5.788 (-1.0%) |
| Graph cache bytes | 4,594 → 4,594 (0.0%) | 4,594 → 4,594 (0.0%) | 4,594 → 4,594 (0.0%) |
| 24-package cache bytes | 5,140 → 5,140 (0.0%) | 5,140 → 5,140 (0.0%) | 5,140 → 5,140 (0.0%) |

## Project commands

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| info | 1.121 → 1.145 (+2.2%) | 8.848 → 8.921 (+0.8%) | 3.849 → 3.993 (+3.7%) |
| check | 7.177 → 7.392 (+3.0%) | 17.237 → 17.339 (+0.6%) | 9.641 → 9.522 (-1.2%) |
| cold | 7.838 → 8.298 (+5.9%) | 20.458 → 21.151 (+3.4%) | 11.410 → 11.884 (+4.2%) |
| unchanged | 1.534 → 1.576 (+2.7%) | 9.465 → 9.473 (+0.1%) | 4.701 → 4.837 (+2.9%) |
| edited | 1.983 → 2.004 (+1.0%) | 11.860 → 11.729 (-1.1%) | 6.591 → 6.030 (-8.5%) |
| last | 1.990 → 2.022 (+1.6%) | 11.888 → 11.849 (-0.3%) | 6.013 → 5.996 (-0.3%) |
| buffer | 2.208 → 2.257 (+2.2%) | 12.291 → 12.353 (+0.5%) | 6.699 → 7.116 (+6.2%) |
| multiple | 1.921 → 1.961 (+2.1%) | 11.733 → 11.685 (-0.4%) | 7.450 → 7.066 (-5.2%) |
| interface | 7.772 → 8.118 (+4.5%) | 19.868 → 20.482 (+3.1%) | 14.235 → 19.378 (+36.1%) |
| symbols | 7.270 → 7.500 (+3.2%) | 18.797 → 18.854 (+0.3%) | 9.465 → 9.151 (-3.3%) |
| tree | 0.987 → 0.989 (+0.2%) | 6.745 → 6.805 (+0.9%) | 3.764 → 3.711 (-1.4%) |

## Execution and build time by backend

Geometric mean of workload median ratios. Each workload has equal weight within its suite. The Rust repeat used a second runner. The 720-race Vértice championship is a separate row.

| Suite · metric (programs) | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| rust · process (10) | +0.1% | +0.2% | +1.8% |
| rust · build (10) | +2.5% | +2.5% | 0.0% |
| repeat · process (10) | -0.9% | 0.0% | +0.6% |
| repeat · build (10) | +2.6% | +2.7% | +5.5% |
| host · process (10) | -1.2% | -0.8% | -2.1% |
| host · build (10) | +2.2% | +1.3% | -0.4% |
| native · process (4) | 0.0% | -0.3% | +2.5% |
| native · build (4) | +2.3% | -0.7% | -0.4% |
| vertice · process (1) | +1.4% | -0.4% | +2.4% |
| vertice · build (1) | +2.7% | +2.9% | +2.5% |
| large · process (2) | +1.1% | -0.5% | +3.3% |
| large · build (2) | +2.5% | +1.4% | +6.3% |

## Default Rust backend

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 4.623 → 4.613 (-0.2%) | 10.601 → 10.668 (+0.6%) | 9.241 → 8.104 (-12.3%) |
| fib | 1.836 → 1.857 (+1.1%) | 7.352 → 7.236 (-1.6%) | 7.065 → 7.767 (+9.9%) |
| primes | 39.871 → 39.992 (+0.3%) | 45.710 → 45.716 (0.0%) | 39.675 → 37.125 (-6.4%) |
| laps | 6.123 → 6.152 (+0.5%) | 11.546 → 11.597 (+0.4%) | 15.412 → 17.695 (+14.8%) |
| utf8 | 11.600 → 11.567 (-0.3%) | 42.715 → 43.106 (+0.9%) | 23.751 → 25.178 (+6.0%) |
| list | 0.727 → 0.731 (+0.5%) | 5.931 → 5.947 (+0.3%) | 3.516 → 3.501 (-0.4%) |
| map | 0.914 → 0.908 (-0.7%) | 6.307 → 6.298 (-0.1%) | 7.240 → 6.949 (-4.0%) |
| strings | 6.469 → 6.501 (+0.5%) | 14.933 → 14.839 (-0.6%) | 25.011 → 23.001 (-8.0%) |
| gc | 3.978 → 3.962 (-0.4%) | 16.271 → 16.547 (+1.7%) | 17.597 → 18.887 (+7.3%) |
| inspect | 0.715 → 0.717 (+0.2%) | 6.085 → 6.081 (-0.1%) | 2.867 → 3.305 (+15.3%) |

[Linux x86-64 builds and sizes](linux/rust/summary.md) · [Windows x86-64 builds and sizes](windows/rust/summary.md) · [macOS ARM64 builds and sizes](macos/rust/summary.md)

## Rust on a second runner

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 5.137 → 5.119 (-0.4%) | 9.535 → 9.618 (+0.9%) | 9.562 → 9.716 (+1.6%) |
| primes | 45.339 → 45.457 (+0.3%) | 39.510 → 39.560 (+0.1%) | 44.109 → 44.909 (+1.8%) |
| gc | 4.888 → 5.001 (+2.3%) | 13.001 → 12.967 (-0.3%) | 11.696 → 12.032 (+2.9%) |
| list | 0.849 → 0.845 (-0.5%) | 5.456 → 5.475 (+0.4%) | 3.152 → 3.111 (-1.3%) |
| inspect | 0.851 → 0.845 (-0.6%) | 5.225 → 5.227 (+0.1%) | 2.994 → 3.027 (+1.1%) |
| fib | 2.317 → 2.261 (-2.4%) | 6.783 → 6.747 (-0.5%) | 6.145 → 6.442 (+4.8%) |
| map | 1.066 → 1.057 (-0.9%) | 5.839 → 5.767 (-1.2%) | 5.827 → 5.930 (+1.8%) |
| strings | 8.859 → 8.385 (-5.3%) | 13.987 → 14.141 (+1.1%) | 14.993 → 14.939 (-0.4%) |
| utf8 | 14.691 → 15.159 (+3.2%) | 30.249 → 30.315 (+0.2%) | 23.818 → 22.239 (-6.6%) |
| laps | 7.889 → 7.569 (-4.0%) | 11.457 → 11.403 (-0.5%) | 10.822 → 10.893 (+0.7%) |

[Linux x86-64 builds and sizes](linux/repeat/summary.md) · [Windows x86-64 builds and sizes](windows/repeat/summary.md) · [macOS ARM64 builds and sizes](macos/repeat/summary.md)

## C11

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 10.805 → 10.822 (+0.2%) | 17.179 → 17.257 (+0.5%) | 15.716 → 15.982 (+1.7%) |
| fib | 6.671 → 6.672 (0.0%) | 11.903 → 11.824 (-0.7%) | 8.290 → 8.488 (+2.4%) |
| primes | 58.658 → 58.570 (-0.1%) | 65.253 → 65.069 (-0.3%) | 37.850 → 38.863 (+2.7%) |
| laps | 10.283 → 10.518 (+2.3%) | 33.026 → 33.161 (+0.4%) | 15.386 → 15.147 (-1.6%) |
| utf8 | 19.917 → 19.596 (-1.6%) | 29.450 → 31.434 (+6.7%) | 22.796 → 23.016 (+1.0%) |
| list | 0.862 → 0.890 (+3.2%) | 6.378 → 6.346 (-0.5%) | 3.144 → 3.268 (+4.0%) |
| map | 1.408 → 1.420 (+0.9%) | 6.963 → 6.950 (-0.2%) | 3.344 → 3.318 (-0.8%) |
| strings | 13.886 → 11.563 (-16.7%) | 21.990 → 18.714 (-14.9%) | 14.933 → 12.814 (-14.2%) |
| gc | 22.985 → 23.883 (+3.9%) | 33.052 → 33.806 (+2.3%) | 16.269 → 14.878 (-8.5%) |
| inspect | 0.739 → 0.723 (-2.1%) | 6.365 → 6.371 (+0.1%) | 2.911 → 2.750 (-5.5%) |

[Linux x86-64 builds and sizes](linux/host/summary.md) · [Windows x86-64 builds and sizes](windows/host/summary.md) · [macOS ARM64 builds and sizes](macos/host/summary.md)

## Direct native

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 8.585 → 8.588 (0.0%) | 13.288 → 13.207 (-0.6%) | 17.869 → 18.073 (+1.1%) |
| fib | 6.364 → 6.365 (0.0%) | 11.004 → 10.989 (-0.1%) | 11.534 → 10.978 (-4.8%) |
| primes | 58.208 → 58.203 (0.0%) | 63.752 → 63.693 (-0.1%) | 48.503 → 48.410 (-0.2%) |
| calls | 4.789 → 4.792 (+0.1%) | 9.377 → 9.348 (-0.3%) | 10.347 → 11.885 (+14.9%) |

[Linux x86-64 builds and sizes](linux/native/summary.md) · [Windows x86-64 builds and sizes](windows/native/summary.md) · [macOS ARM64 builds and sizes](macos/native/summary.md)

## Vértice

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| vertice | 61.444 → 62.292 (+1.4%) | 122.761 → 122.316 (-0.4%) | 81.642 → 83.598 (+2.4%) |

[Linux x86-64 builds and sizes](linux/vertice/summary.md) · [Windows x86-64 builds and sizes](windows/vertice/summary.md) · [macOS ARM64 builds and sizes](macos/vertice/summary.md)

## 4,096 list entries

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| inspect | 0.832 → 0.834 (+0.3%) | 5.911 → 5.878 (-0.6%) | 3.491 → 3.540 (+1.4%) |
| list | 0.846 → 0.844 (-0.2%) | 6.655 → 6.638 (-0.3%) | 3.736 → 3.747 (+0.3%) |

[Linux x86-64 builds and sizes](linux/original/summary.md) · [Windows x86-64 builds and sizes](windows/original/summary.md) · [macOS ARM64 builds and sizes](macos/original/summary.md)

## 2,097,152 list entries

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| inspect | 1.877 → 1.931 (+2.9%) | 6.498 → 6.427 (-1.1%) | 7.083 → 7.106 (+0.3%) |
| list | 4.327 → 4.299 (-0.7%) | 7.127 → 7.129 (0.0%) | 11.020 → 11.714 (+6.3%) |

[Linux x86-64 builds and sizes](linux/large/summary.md) · [Windows x86-64 builds and sizes](windows/large/summary.md) · [macOS ARM64 builds and sizes](macos/large/summary.md)

## C11 managed memory on Linux

Instrumented runs are separate from time measurements. The managed heap excludes stacks, static literals and transient I/O buffers. The reserved peak also includes cached blocks. Both versions finished with zero live and cached bytes.

| Program | Peak bytes | Reserved peak | Allocator calls | Collections |
| --- | ---: | ---: | ---: | ---: |
| race | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 (0.0%) |
| fib | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 (0.0%) |
| primes | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 (0.0%) |
| laps | 66,180 → 49,642 (-25.0%) | 66,792 → 50,171 (-24.9%) | 3,703 → 3,212 (-13.3%) | 381 → 508 (+33.3%) |
| utf8 | 66,170 → 49,778 (-24.8%) | 66,170 → 50,141 (-24.2%) | 1,058 → 5,481 (+418.1%) | 642 → 855 (+33.2%) |
| list | 218,544 → 203,136 (-7.1%) | 218,544 → 203,136 (-7.1%) | 45 → 45 (0.0%) | 7 → 9 (+28.6%) |
| map | 116,976 → 111,296 (-4.9%) | 116,976 → 111,296 (-4.9%) | 40 → 40 (0.0%) | 4 → 5 (+25.0%) |
| strings | 67,611 → 50,750 (-24.9%) | 69,629 → 52,095 (-25.2%) | 3,704 → 3,749 (+1.2%) | 811 → 1,082 (+33.4%) |
| gc | 165,568 → 125,264 (-24.3%) | 166,624 → 125,440 (-24.7%) | 6,809 → 10,445 (+53.4%) | 386 → 602 (+56.0%) |
| inspect | 218,544 → 173,216 (-20.7%) | 218,544 → 173,216 (-20.7%) | 44 → 44 (0.0%) | 6 → 8 (+33.3%) |

## HTTP p95 across four rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 0.194 → 0.192 (-1.1%) | 15.645 → 15.794 (+0.9%) | 0.461 → 0.490 (+6.1%) |
| /health · 8 clients | 2.647 → 2.585 (-2.3%) | 4.224 → 12.241 (+189.8%) | 2.824 → 3.064 (+8.5%) |
| /health · 32 clients | 9.822 → 9.680 (-1.4%) | 12.627 → 12.222 (-3.2%) | 10.703 → 12.969 (+21.2%) |
| /health · 128 clients | 32.239 → 32.946 (+2.2%) | 41.471 → 42.298 (+2.0%) | 43.290 → 36.770 (-15.1%) |
| /profile · 1 client | 0.321 → 0.323 (+0.5%) | 15.847 → 15.885 (+0.2%) | 0.910 → 0.889 (-2.3%) |
| /profile · 8 clients | 2.576 → 2.525 (-2.0%) | 25.399 → 25.508 (+0.4%) | 3.145 → 3.205 (+1.9%) |
| /profile · 32 clients | 9.790 → 9.850 (+0.6%) | 26.467 → 26.201 (-1.0%) | 11.629 → 9.843 (-15.4%) |
| /profile · 128 clients | 33.746 → 33.054 (-2.1%) | 59.188 → 61.458 (+3.8%) | 28.958 → 27.767 (-4.1%) |

## HTTP throughput in requests per second

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 5,320 → 5,541 (+4.2%) | 363 → 339 (-6.5%) | 3,381 → 3,082 (-8.8%) |
| /health · 8 clients | 4,555 → 4,577 (+0.5%) | 2,740 → 2,268 (-17.2%) | 5,160 → 4,193 (-18.7%) |
| /health · 32 clients | 4,580 → 4,573 (-0.2%) | 3,311 → 3,518 (+6.3%) | 4,555 → 3,998 (-12.2%) |
| /health · 128 clients | 4,386 → 4,370 (-0.4%) | 3,344 → 3,396 (+1.6%) | 3,534 → 3,618 (+2.4%) |
| /profile · 1 client | 3,215 → 3,170 (-1.4%) | 368 → 336 (-8.7%) | 1,781 → 1,697 (-4.7%) |
| /profile · 8 clients | 4,269 → 4,319 (+1.2%) | 780 → 758 (-2.8%) | 3,638 → 3,730 (+2.5%) |
| /profile · 32 clients | 4,273 → 4,261 (-0.3%) | 1,560 → 1,514 (-3.0%) | 5,269 → 4,448 (-15.6%) |
| /profile · 128 clients | 4,103 → 4,065 (-0.9%) | 2,009 → 1,950 (-2.9%) | 3,957 → 3,984 (+0.7%) |

## HTTP p95 across twelve confirmation rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 0.200 → 0.192 (-4.2%) | 15.652 → 15.791 (+0.9%) | 0.631 → 0.554 (-12.2%) |
| /health · 8 clients | 2.512 → 2.548 (+1.4%) | 17.598 → 16.326 (-7.2%) | 3.645 → 3.547 (-2.7%) |
| /profile · 1 client | 0.329 → 0.333 (+1.3%) | 16.133 → 15.909 (-1.4%) | 1.038 → 1.020 (-1.8%) |
| /profile · 8 clients | 2.578 → 2.536 (-1.6%) | 24.217 → 24.652 (+1.8%) | 3.674 → 4.083 (+11.1%) |

## HTTP startup and allocations

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| First response | 1.311 → 1.294 (-1.3%) | 22.856 → 23.793 (+4.1%) | 7.014 → 5.649 (-19.5%) |
| /health calls | 15 → 15 (0.0%) | 15 → 15 (0.0%) | 15 → 15 (0.0%) |
| /profile calls | 1,932 → 1,932 (0.0%) | 1,953 → 1,953 (0.0%) | 1,932 → 1,932 (0.0%) |

## Windows loopback checks

Twelve balanced rounds vary the order of the servers. The separate phase measurements use 18 rounds with a byte-identical copy of the baseline as a control.

| Route | Balanced p95 | Balanced wall time |
| --- | ---: | ---: |
| /health x1 | 15.656 → 15.806 (+1.0%) | 526.632 → 537.539 (+2.1%) |
| /health x8 | 11.933 → 10.663 (-10.6%) | 84.365 → 85.920 (+1.8%) |
| /profile x1 | 16.072 → 15.904 (-1.0%) | 661.786 → 631.758 (-4.5%) |
| /profile x8 | 24.283 → 24.877 (+2.4%) | 249.612 → 251.643 (+0.8%) |

| /health clients | 1.1.0 wall | 1.2.0 wall | 1.1.0 copy wall |
| --- | ---: | ---: | ---: |
| 1 | 522.162 | 521.495 | 561.363 |
| 8 | 94.995 | 110.823 | 81.485 |

## Local Linux experiment with one sequential client

The same client requests keep-alive in all three modes. The original server closes each connection. Only the last column of timings uses `serve_keep_alive`. The test checks socket identity on every request. Each p95 in milliseconds is the median of twelve rounds. These results are separate from the CI comparisons. [Local samples](keepalive.json)

| Route | 1.1.0 | 1.2.0 default | 1.2.0 persistent | vs 1.1.0 | vs 1.2.0 default |
| --- | ---: | ---: | ---: | ---: | ---: |
| /health | 0.152 | 0.174 | 0.097 | -36.5% | -44.4% |
| /profile | 0.296 | 0.290 | 0.219 | -26.2% | -24.6% |

## Effect of the last compiler changes

Each percentage is relative to 1.1.0 in its own job. The [previous run](previous/) used `53149b8` with tracing linked into every C11 executable. `b7b1f56` links it on demand, batches incremental checks and preserves UTF-8 lengths through joins and trims. Different runners can contribute to the differences.

| Platform | Previous C11 build | Final C11 build | Previous edit | Final edit |
| --- | ---: | ---: | ---: | ---: |
| Linux x86-64 | +64.7% | +2.2% | +0.3% | +1.4% |
| Windows x86-64 | +301.0% | +1.3% | -0.9% | 0.0% |
| macOS ARM64 | +29.9% | -0.4% | +22.8% | -1.0% |

## Slowdown signals

9 series meet both criteria. The median increased at least 10% and at least 75% of the pairs were slower. This screen covers build, process, HTTP wall and p95 times. Related signals can reflect the same underlying workload. Small samples need confirmation.

| Platform | Suite | Workload | Metric | Change | Pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| windows | api | /health x8 | wall | +20.9% | 4 |
| windows | api | /health x8 | p95 | +189.8% | 4 |
| windows | confirmation | /health x1 | wall | +23.2% | 12 |
| macos | repeat | list | build | +10.1% | 8 |
| macos | repeat | inspect | build | +16.0% | 8 |
| macos | api | /health x8 | wall | +18.4% | 4 |
| macos | api | /health x32 | wall | +14.4% | 4 |
| macos | api | /health x32 | p95 | +21.2% | 4 |
| macos | api | /profile x32 | wall | +12.7% | 4 |

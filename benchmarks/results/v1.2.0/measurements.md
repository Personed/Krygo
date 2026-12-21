# Paired measurements

[Interpretation](README.md) · [CSV](comparison.csv) · [Archive manifest](sources.json)

Each cell reads from 1.1.0 to the measured 1.2.0 build. Times are in milliseconds unless marked otherwise. Lower times are faster. Each percentage compares two medians on the same runner.

## Compiler and project checks

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Clean compiler build | 6,543.698 → 6,663.927 (+1.8%) | 9,431.014 → 9,651.506 (+2.3%) | 10,940.189 → 11,390.393 (+4.1%) |
| Compiler bytes | 1,709,592 → 1,637,024 (-4.2%) | 1,401,344 → 1,293,824 (-7.7%) | 1,372,496 → 1,450,400 (+5.7%) |
| Check 2,304 functions | 5.484 → 5.880 (+7.2%) | 19.822 → 20.297 (+2.4%) | 12.751 → 13.187 (+3.4%) |
| Unchanged graph | 0.952 → 0.965 (+1.4%) | 10.475 → 10.434 (-0.4%) | 8.698 → 7.473 (-14.1%) |
| Edit one function | 1.495 → 1.492 (-0.2%) | 13.027 → 12.950 (-0.6%) | 7.806 → 7.649 (-2.0%) |
| Graph cache bytes | 4,594 → 4,594 (0.0%) | 4,594 → 4,594 (0.0%) | 4,594 → 4,594 (0.0%) |
| 24-package cache bytes | 5,140 → 5,140 (0.0%) | 5,140 → 5,140 (0.0%) | 5,140 → 5,140 (0.0%) |

## Project commands

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| info | 1.305 → 1.327 (+1.7%) | 8.938 → 9.039 (+1.1%) | 5.084 → 5.132 (+0.9%) |
| check | 8.533 → 8.886 (+4.1%) | 17.845 → 18.025 (+1.0%) | 10.900 → 11.018 (+1.1%) |
| cold | 9.523 → 10.106 (+6.1%) | 22.098 → 22.404 (+1.4%) | 15.413 → 13.873 (-10.0%) |
| unchanged | 1.719 → 1.760 (+2.4%) | 10.204 → 10.166 (-0.4%) | 6.527 → 6.449 (-1.2%) |
| edited | 2.146 → 2.143 (-0.2%) | 12.537 → 12.580 (+0.3%) | 8.768 → 7.554 (-13.9%) |
| last | 2.232 → 2.256 (+1.1%) | 12.660 → 12.626 (-0.3%) | 8.787 → 8.695 (-1.0%) |
| buffer | 2.492 → 2.557 (+2.6%) | 13.014 → 12.947 (-0.5%) | 6.389 → 6.604 (+3.4%) |
| multiple | 2.212 → 2.229 (+0.8%) | 12.737 → 12.658 (-0.6%) | 6.400 → 6.431 (+0.5%) |
| interface | 9.382 → 9.801 (+4.5%) | 20.979 → 21.163 (+0.9%) | 11.611 → 12.018 (+3.5%) |
| symbols | 8.510 → 9.004 (+5.8%) | 19.274 → 19.434 (+0.8%) | 11.193 → 11.275 (+0.7%) |
| tree | 1.156 → 1.150 (-0.4%) | 7.237 → 7.284 (+0.7%) | 5.225 → 5.156 (-1.3%) |

## Execution and build time by backend

Geometric mean of workload median ratios. Each workload has equal weight within its suite. The Rust repeat used a second runner. The 720-race Vértice championship is a separate row.

| Suite · metric (programs) | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| rust · process (10) | -0.5% | -0.4% | -1.9% |
| rust · build (10) | +1.4% | +0.5% | +1.3% |
| repeat · process (10) | -0.3% | -0.2% | -1.1% |
| repeat · build (10) | +1.0% | 0.0% | +1.2% |
| host · process (10) | -0.9% | -1.1% | -1.7% |
| host · build (10) | +2.1% | +1.5% | +6.8% |
| native · process (4) | -0.1% | -0.2% | -2.5% |
| native · build (4) | +0.8% | +0.5% | -12.4% |
| vertice · process (1) | -5.4% | -10.1% | -10.4% |
| vertice · build (1) | -1.9% | -2.8% | +9.1% |
| large · process (2) | +1.9% | +0.1% | +0.6% |
| large · build (2) | +1.4% | +0.9% | -3.0% |

## Default Rust backend

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 5.152 → 5.023 (-2.5%) | 10.329 → 10.298 (-0.3%) | 13.037 → 12.868 (-1.3%) |
| fib | 2.350 → 2.270 (-3.4%) | 7.169 → 7.143 (-0.4%) | 7.486 → 7.845 (+4.8%) |
| primes | 45.476 → 45.404 (-0.2%) | 47.820 → 47.445 (-0.8%) | 36.971 → 38.747 (+4.8%) |
| laps | 7.832 → 7.930 (+1.2%) | 11.908 → 11.634 (-2.3%) | 13.383 → 14.458 (+8.0%) |
| utf8 | 14.673 → 14.938 (+1.8%) | 44.871 → 45.142 (+0.6%) | 32.991 → 27.866 (-15.5%) |
| list | 0.869 → 0.866 (-0.3%) | 6.087 → 6.030 (-0.9%) | 6.196 → 6.686 (+7.9%) |
| map | 1.093 → 1.087 (-0.5%) | 6.263 → 6.263 (0.0%) | 4.693 → 4.268 (-9.1%) |
| strings | 8.878 → 8.383 (-5.6%) | 15.339 → 15.381 (+0.3%) | 21.051 → 19.403 (-7.8%) |
| gc | 4.925 → 5.222 (+6.0%) | 16.351 → 16.448 (+0.6%) | 13.103 → 11.875 (-9.4%) |
| inspect | 0.879 → 0.868 (-1.3%) | 6.096 → 6.020 (-1.2%) | 4.849 → 4.918 (+1.4%) |

[Linux x86-64 builds and sizes](linux/rust/summary.md) · [Windows x86-64 builds and sizes](windows/rust/summary.md) · [macOS ARM64 builds and sizes](macos/rust/summary.md)

## Rust on a second runner

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 4.268 → 4.256 (-0.3%) | 8.642 → 8.571 (-0.8%) | 11.143 → 11.119 (-0.2%) |
| primes | 38.148 → 38.091 (-0.2%) | 41.637 → 41.536 (-0.2%) | 49.614 → 49.188 (-0.9%) |
| gc | 3.609 → 3.596 (-0.4%) | 14.367 → 14.341 (-0.2%) | 13.738 → 13.112 (-4.6%) |
| list | 0.581 → 0.582 (+0.2%) | 5.203 → 5.192 (-0.2%) | 2.912 → 3.040 (+4.4%) |
| inspect | 0.589 → 0.587 (-0.4%) | 5.220 → 5.215 (-0.1%) | 4.575 → 4.453 (-2.7%) |
| fib | 1.920 → 1.885 (-1.8%) | 6.187 → 6.146 (-0.7%) | 4.389 → 4.184 (-4.7%) |
| map | 0.758 → 0.748 (-1.3%) | 5.383 → 5.361 (-0.4%) | 2.624 → 2.526 (-3.7%) |
| strings | 5.905 → 5.896 (-0.2%) | 12.178 → 12.313 (+1.1%) | 18.159 → 19.304 (+6.3%) |
| utf8 | 11.046 → 11.148 (+0.9%) | 28.563 → 28.613 (+0.2%) | 26.827 → 26.873 (+0.2%) |
| laps | 6.186 → 6.201 (+0.2%) | 9.810 → 9.719 (-0.9%) | 16.872 → 16.139 (-4.3%) |

[Linux x86-64 builds and sizes](linux/repeat/summary.md) · [Windows x86-64 builds and sizes](windows/repeat/summary.md) · [macOS ARM64 builds and sizes](macos/repeat/summary.md)

## C11

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 13.225 → 13.200 (-0.2%) | 17.652 → 17.671 (+0.1%) | 20.790 → 20.288 (-2.4%) |
| fib | 7.712 → 7.701 (-0.1%) | 11.968 → 12.004 (+0.3%) | 9.528 → 9.829 (+3.2%) |
| primes | 66.810 → 66.873 (+0.1%) | 65.465 → 66.060 (+0.9%) | 41.057 → 39.839 (-3.0%) |
| laps | 13.156 → 13.306 (+1.1%) | 33.360 → 33.499 (+0.4%) | 14.630 → 14.439 (-1.3%) |
| utf8 | 22.631 → 23.419 (+3.5%) | 31.207 → 31.585 (+1.2%) | 24.896 → 24.656 (-1.0%) |
| list | 0.992 → 1.032 (+4.1%) | 6.325 → 6.297 (-0.4%) | 2.413 → 2.402 (-0.4%) |
| map | 2.069 → 2.126 (+2.8%) | 7.052 → 7.039 (-0.2%) | 4.650 → 5.169 (+11.2%) |
| strings | 16.065 → 12.970 (-19.3%) | 21.847 → 18.609 (-14.8%) | 22.009 → 18.432 (-16.3%) |
| gc | 25.991 → 26.996 (+3.9%) | 33.198 → 34.013 (+2.5%) | 30.175 → 30.730 (+1.8%) |
| inspect | 0.876 → 0.858 (-2.1%) | 6.086 → 6.072 (-0.2%) | 6.406 → 6.002 (-6.3%) |

[Linux x86-64 builds and sizes](linux/host/summary.md) · [Windows x86-64 builds and sizes](windows/host/summary.md) · [macOS ARM64 builds and sizes](macos/host/summary.md)

## Direct native

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 9.825 → 9.818 (-0.1%) | 13.521 → 13.410 (-0.8%) | 26.950 → 26.108 (-3.1%) |
| fib | 7.376 → 7.372 (-0.1%) | 10.947 → 10.973 (+0.2%) | 17.463 → 17.138 (-1.9%) |
| primes | 66.508 → 66.514 (0.0%) | 63.799 → 63.979 (+0.3%) | 70.072 → 68.301 (-2.5%) |
| calls | 5.533 → 5.514 (-0.3%) | 9.448 → 9.409 (-0.4%) | 16.128 → 15.750 (-2.3%) |

[Linux x86-64 builds and sizes](linux/native/summary.md) · [Windows x86-64 builds and sizes](windows/native/summary.md) · [macOS ARM64 builds and sizes](macos/native/summary.md)

## Vértice

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| vertice | 74.984 → 70.945 (-5.4%) | 130.798 → 117.639 (-10.1%) | 86.347 → 77.325 (-10.4%) |

[Linux x86-64 builds and sizes](linux/vertice/summary.md) · [Windows x86-64 builds and sizes](windows/vertice/summary.md) · [macOS ARM64 builds and sizes](macos/vertice/summary.md)

## 4,096 list entries

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| inspect | 0.575 → 0.577 (+0.3%) | 6.038 → 6.011 (-0.5%) | 3.716 → 3.687 (-0.8%) |
| list | 0.574 → 0.575 (+0.1%) | 6.864 → 6.870 (+0.1%) | 3.107 → 3.086 (-0.7%) |

[Linux x86-64 builds and sizes](linux/original/summary.md) · [Windows x86-64 builds and sizes](windows/original/summary.md) · [macOS ARM64 builds and sizes](macos/original/summary.md)

## 2,097,152 list entries

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| inspect | 1.368 → 1.342 (-1.9%) | 7.494 → 7.519 (+0.3%) | 3.874 → 3.966 (+2.4%) |
| list | 3.327 → 3.521 (+5.8%) | 9.528 → 9.516 (-0.1%) | 12.494 → 12.349 (-1.2%) |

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

## macOS concurrent health checks

The three /health signals repeated in the first two runs. Each row compares medians against 1.1.0 on the same runner. Wall time covers 200 fresh connections. P95 is the median of round percentiles. Counts show slower pairs. Only the last two rows contribute to the current CSV.

| Revision | Rounds | 8 · wall | 32 · wall | 32 · p95 | Allocation calls |
| --- | ---: | ---: | ---: | ---: | ---: |
| [b7b1f56](https://github.com/Personed/Krygo/actions/runs/50701903846) | [4](previous/macos/b7b1f56.json) | +18.4% (4/4) | +14.4% (3/4) | +21.2% (3/4) | 15 → 15 |
| [57b61ba](https://github.com/Personed/Krygo/actions/runs/50702893174) | [4](previous/macos/57b61ba.json) | +14.0% (3/4) | +18.7% (4/4) | +16.5% (4/4) | 15 → 15 |
| [51feb26](https://github.com/Personed/Krygo/actions/runs/50705060901) | [4](previous/macos/51feb26.json) | +15.8% (3/4) | -1.1% (1/4) | -4.7% (1/4) | 15 → 7 |
| [51feb26](https://github.com/Personed/Krygo/actions/runs/50705060901) | [12](previous/macos/51feb26-confirmation.json) | -14.7% (4/12) | +1.3% (8/12) | +3.9% (6/12) | 15 → 7 |
| [bc95044](https://github.com/Personed/Krygo/actions/runs/50705574883) | [4](previous/macos/bc95044.json) | +9.9% (2/4) | +9.2% (2/4) | +11.9% (2/4) | 15 → 5 |
| [bc95044](https://github.com/Personed/Krygo/actions/runs/50705574883) | [12](previous/macos/bc95044-confirmation.json) | -1.5% (6/12) | -6.7% (3/12) | -5.7% (5/12) | 15 → 5 |
| [c75532e](https://github.com/Personed/Krygo/actions/runs/50706830851) | [4](previous/macos/c75532e.json) | +6.1% (3/4) | -5.8% (2/4) | -1.5% (2/4) | 15 → 5 |
| [c75532e](https://github.com/Personed/Krygo/actions/runs/50706830851) | [12](previous/macos/c75532e-confirmation.json) | -18.1% (6/12) | +2.1% (5/12) | +5.3% (5/12) | 15 → 5 |
| [21601d3](https://github.com/Personed/Krygo/actions/runs/50711026463) | [4](previous/macos/21601d3.json) | +4.5% (1/4) | -15.8% (1/4) | -13.5% (1/4) | 15 → 5 |
| [21601d3](https://github.com/Personed/Krygo/actions/runs/50711026463) | [12](previous/macos/21601d3-confirmation.json) | -0.3% (5/12) | -20.0% (4/12) | -9.6% (7/12) | 15 → 5 |
| [559f04d](https://github.com/Personed/Krygo/actions/runs/50711694653) | [4](previous/macos/559f04d.json) | -6.3% (1/4) | -3.1% (1/4) | +3.5% (1/4) | 15 → 5 |
| [559f04d](https://github.com/Personed/Krygo/actions/runs/50711694653) | [12](previous/macos/559f04d-confirmation.json) | +8.1% (7/12) | +3.0% (6/12) | +6.3% (6/12) | 15 → 5 |
| [c1f46c2](https://github.com/Personed/Krygo/actions/runs/50712991150) | [4](previous/macos/c1f46c2.json) | -7.7% (1/4) | +17.5% (3/4) | +14.7% (3/4) | 15 → 5 |
| [c1f46c2](https://github.com/Personed/Krygo/actions/runs/50712991150) | [12](previous/macos/c1f46c2-confirmation.json) | -9.8% (4/12) | -9.0% (6/12) | +5.5% (6/12) | 15 → 5 |
| [5283264](https://github.com/Personed/Krygo/actions/runs/50713689216) | [4](previous/macos/5283264.json) | -6.0% (1/4) | -18.4% (1/4) | -13.6% (1/4) | 15 → 1 |
| [5283264](https://github.com/Personed/Krygo/actions/runs/50713689216) | [12](previous/macos/5283264-confirmation.json) | +0.6% (7/12) | +23.7% (8/12) | +21.9% (8/12) | 15 → 1 |
| [7bf5870](https://github.com/Personed/Krygo/actions/runs/50715044183) | [4](previous/macos/7bf5870.json) | +17.7% (2/4) | +34.0% (4/4) | +37.7% (4/4) | 15 → 1 |
| [7bf5870](https://github.com/Personed/Krygo/actions/runs/50715044183) | [12](previous/macos/7bf5870-confirmation.json) | -2.4% (5/12) | -5.9% (6/12) | +0.4% (7/12) | 15 → 1 |
| [c7630f3](https://github.com/Personed/Krygo/actions/runs/50719001147) | [4](macos/api.json) | -8.8% (2/4) | -5.9% (2/4) | -1.7% (2/4) | 15 → 1 |
| [c7630f3](https://github.com/Personed/Krygo/actions/runs/50719001147) | [12](macos/confirmation/api.json) | -9.7% (3/12) | +2.1% (5/12) | -2.4% (6/12) | 15 → 1 |

## macOS profile at 128 clients

The first two revisions stopped at 32 clients in the twelve-round test. Since 21601d3, both series include 128 clients. Counts show slower pairs.

| Revision | Rounds | Wall | P95 | Allocation calls |
| --- | ---: | ---: | ---: | ---: |
| [bc95044](https://github.com/Personed/Krygo/actions/runs/50705574883) | [4](previous/macos/bc95044.json) | +21.2% (3/4) | +46.6% (3/4) | 1932 → 1922 |
| [c75532e](https://github.com/Personed/Krygo/actions/runs/50706830851) | [4](previous/macos/c75532e.json) | +10.8% (3/4) | +24.5% (3/4) | 1932 → 1922 |
| [21601d3](https://github.com/Personed/Krygo/actions/runs/50711026463) | [4](previous/macos/21601d3.json) | -13.0% (1/4) | -11.3% (1/4) | 1932 → 1508 |
| [21601d3](https://github.com/Personed/Krygo/actions/runs/50711026463) | [12](previous/macos/21601d3-confirmation.json) | +10.0% (8/12) | +22.2% (9/12) | 1932 → 1508 |
| [559f04d](https://github.com/Personed/Krygo/actions/runs/50711694653) | [4](previous/macos/559f04d.json) | +6.6% (2/4) | +1.0% (3/4) | 1932 → 1196 |
| [559f04d](https://github.com/Personed/Krygo/actions/runs/50711694653) | [12](previous/macos/559f04d-confirmation.json) | +4.5% (4/12) | +2.1% (5/12) | 1932 → 1196 |
| [c1f46c2](https://github.com/Personed/Krygo/actions/runs/50712991150) | [4](previous/macos/c1f46c2.json) | -10.4% (2/4) | -6.2% (2/4) | 1932 → 1196 |
| [c1f46c2](https://github.com/Personed/Krygo/actions/runs/50712991150) | [12](previous/macos/c1f46c2-confirmation.json) | -20.1% (3/12) | -8.8% (3/12) | 1932 → 1196 |
| [5283264](https://github.com/Personed/Krygo/actions/runs/50713689216) | [4](previous/macos/5283264.json) | +4.9% (3/4) | +20.6% (4/4) | 1932 → 1192 |
| [5283264](https://github.com/Personed/Krygo/actions/runs/50713689216) | [12](previous/macos/5283264-confirmation.json) | -0.2% (5/12) | +0.9% (5/12) | 1932 → 1192 |
| [7bf5870](https://github.com/Personed/Krygo/actions/runs/50715044183) | [4](previous/macos/7bf5870.json) | -26.7% (1/4) | -31.3% (1/4) | 1932 → 1192 |
| [7bf5870](https://github.com/Personed/Krygo/actions/runs/50715044183) | [12](previous/macos/7bf5870-confirmation.json) | -12.3% (4/12) | -18.9% (3/12) | 1932 → 1192 |
| [c7630f3](https://github.com/Personed/Krygo/actions/runs/50719001147) | [4](macos/api.json) | -11.9% (1/4) | -15.5% (1/4) | 1932 → 1192 |
| [c7630f3](https://github.com/Personed/Krygo/actions/runs/50719001147) | [12](macos/confirmation/api.json) | -24.1% (2/12) | -17.9% (3/12) | 1932 → 1192 |

## macOS Rust build of race

Each runner builds fresh outputs for both compilers. Counts show slower pairs.

| Revision | Main runner | Second runner |
| --- | ---: | ---: |
| bc95044 | [-28.4% (1/6)](previous/macos/bc95044-rust.json) | [-4.2% (3/8)](previous/macos/bc95044-repeat.json) |
| c75532e | [+11.0% (5/6)](previous/macos/c75532e-rust.json) | [+4.3% (5/8)](previous/macos/c75532e-repeat.json) |
| 21601d3 | [+7.1% (4/6)](previous/macos/21601d3-rust.json) | [+3.2% (4/8)](previous/macos/21601d3-repeat.json) |
| 559f04d | [+7.8% (3/6)](previous/macos/559f04d-rust.json) | [-1.3% (4/8)](previous/macos/559f04d-repeat.json) |
| c1f46c2 | [-0.5% (2/6)](previous/macos/c1f46c2-rust.json) | [-5.4% (2/8)](previous/macos/c1f46c2-repeat.json) |
| 5283264 | [+1.7% (4/6)](previous/macos/5283264-rust.json) | [-5.8% (1/8)](previous/macos/5283264-repeat.json) |
| 7bf5870 | [-4.8% (4/6)](previous/macos/7bf5870-rust.json) | [+4.9% (5/8)](previous/macos/7bf5870-repeat.json) |
| c7630f3 | [+0.1% (2/6)](macos/rust/samples.json) | [+1.3% (4/8)](macos/repeat/samples.json) |

## HTTP wall time across four rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 26.530 → 27.212 (+2.6%) | 729.216 → 934.104 (+28.1%) | 59.978 → 50.210 (-16.3%) |
| /health · 8 clients | 31.575 → 31.543 (-0.1%) | 121.183 → 128.823 (+6.3%) | 40.614 → 37.050 (-8.8%) |
| /health · 32 clients | 31.951 → 31.792 (-0.5%) | 75.341 → 72.105 (-4.3%) | 43.127 → 40.590 (-5.9%) |
| /health · 128 clients | 34.744 → 34.858 (+0.3%) | 73.479 → 71.852 (-2.2%) | 44.156 → 52.168 (+18.1%) |
| /profile · 1 client | 42.561 → 37.709 (-11.4%) | 652.627 → 631.380 (-3.3%) | 96.498 → 108.886 (+12.8%) |
| /profile · 8 clients | 34.205 → 34.356 (+0.4%) | 330.729 → 309.610 (-6.4%) | 39.031 → 39.368 (+0.9%) |
| /profile · 32 clients | 33.494 → 33.386 (-0.3%) | 141.574 → 138.702 (-2.0%) | 46.696 → 44.350 (-5.0%) |
| /profile · 128 clients | 35.920 → 35.584 (-0.9%) | 115.240 → 104.755 (-9.1%) | 54.383 → 47.936 (-11.9%) |

## HTTP p95 across four rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 0.144 → 0.145 (+0.3%) | 15.717 → 15.839 (+0.8%) | 0.443 → 0.357 (-19.4%) |
| /health · 8 clients | 1.915 → 1.993 (+4.1%) | 20.313 → 17.143 (-15.6%) | 2.645 → 2.398 (-9.4%) |
| /health · 32 clients | 7.201 → 6.921 (-3.9%) | 16.329 → 16.427 (+0.6%) | 9.893 → 9.726 (-1.7%) |
| /health · 128 clients | 22.323 → 22.689 (+1.6%) | 51.280 → 48.715 (-5.0%) | 32.087 → 38.360 (+19.6%) |
| /profile · 1 client | 0.232 → 0.206 (-11.4%) | 15.825 → 15.923 (+0.6%) | 0.740 → 0.852 (+15.2%) |
| /profile · 8 clients | 1.887 → 1.980 (+4.9%) | 26.065 → 25.880 (-0.7%) | 2.409 → 2.573 (+6.8%) |
| /profile · 32 clients | 7.485 → 7.130 (-4.7%) | 26.242 → 26.244 (0.0%) | 10.198 → 10.674 (+4.7%) |
| /profile · 128 clients | 23.849 → 23.711 (-0.6%) | 69.822 → 63.614 (-8.9%) | 32.954 → 27.839 (-15.5%) |

## HTTP throughput in requests per second

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 7,551 → 7,377 (-2.3%) | 274 → 215 (-21.8%) | 3,335 → 3,988 (+19.6%) |
| /health · 8 clients | 6,334 → 6,341 (+0.1%) | 1,673 → 1,553 (-7.1%) | 4,924 → 5,472 (+11.1%) |
| /health · 32 clients | 6,260 → 6,291 (+0.5%) | 2,665 → 2,775 (+4.1%) | 4,650 → 4,995 (+7.4%) |
| /health · 128 clients | 5,756 → 5,738 (-0.3%) | 2,723 → 2,784 (+2.2%) | 4,530 → 3,835 (-15.3%) |
| /profile · 1 client | 4,699 → 5,304 (+12.9%) | 307 → 326 (+6.1%) | 2,078 → 1,889 (-9.1%) |
| /profile · 8 clients | 5,847 → 5,821 (-0.4%) | 605 → 646 (+6.8%) | 5,132 → 5,081 (-1.0%) |
| /profile · 32 clients | 5,971 → 5,991 (+0.3%) | 1,413 → 1,442 (+2.1%) | 4,287 → 4,514 (+5.3%) |
| /profile · 128 clients | 5,568 → 5,621 (+0.9%) | 1,736 → 1,909 (+10.0%) | 3,706 → 4,206 (+13.5%) |

## HTTP wall time across twelve confirmation rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 28.558 → 28.426 (-0.5%) | 742.870 → 924.227 (+24.4%) | 71.450 → 70.408 (-1.5%) |
| /health · 8 clients | 31.441 → 31.475 (+0.1%) | 138.011 → 135.062 (-2.1%) | 49.101 → 44.320 (-9.7%) |
| /health · 32 clients | 31.796 → 31.620 (-0.6%) | 77.375 → 75.292 (-2.7%) | 46.786 → 47.756 (+2.1%) |
| /health · 128 clients | 34.462 → 34.662 (+0.6%) | 75.482 → 74.584 (-1.2%) | 48.943 → 48.164 (-1.6%) |
| /profile · 1 client | 39.720 → 37.257 (-6.2%) | 801.185 → 737.958 (-7.9%) | 101.430 → 102.761 (+1.3%) |
| /profile · 8 clients | 34.053 → 34.263 (+0.6%) | 335.420 → 300.591 (-10.4%) | 45.397 → 55.121 (+21.4%) |
| /profile · 32 clients | 33.223 → 33.253 (+0.1%) | 143.133 → 135.800 (-5.1%) | 51.671 → 46.110 (-10.8%) |
| /profile · 128 clients | 35.373 → 35.688 (+0.9%) | 113.035 → 110.373 (-2.4%) | 63.729 → 48.372 (-24.1%) |

## HTTP p95 across twelve confirmation rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 0.153 → 0.152 (-0.5%) | 15.792 → 15.844 (+0.3%) | 0.561 → 0.530 (-5.7%) |
| /health · 8 clients | 1.865 → 1.897 (+1.7%) | 22.689 → 17.655 (-22.2%) | 3.348 → 2.853 (-14.8%) |
| /health · 32 clients | 7.305 → 7.196 (-1.5%) | 16.913 → 16.219 (-4.1%) | 11.511 → 11.231 (-2.4%) |
| /health · 128 clients | 23.197 → 22.897 (-1.3%) | 51.025 → 52.597 (+3.1%) | 33.707 → 31.922 (-5.3%) |
| /profile · 1 client | 0.216 → 0.201 (-6.9%) | 16.182 → 15.978 (-1.3%) | 0.802 → 0.839 (+4.6%) |
| /profile · 8 clients | 1.959 → 1.976 (+0.9%) | 26.441 → 25.500 (-3.6%) | 2.959 → 3.334 (+12.7%) |
| /profile · 32 clients | 7.128 → 7.190 (+0.9%) | 26.861 → 26.506 (-1.3%) | 11.483 → 10.272 (-10.5%) |
| /profile · 128 clients | 23.785 → 23.696 (-0.4%) | 68.012 → 67.551 (-0.7%) | 37.639 → 30.888 (-17.9%) |

## HTTP startup and allocations

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| First response | 0.946 → 0.967 (+2.2%) | 24.665 → 15.991 (-35.2%) | 5.041 → 4.963 (-1.5%) |
| /health calls | 15 → 1 (-93.3%) | 15 → 1 (-93.3%) | 15 → 1 (-93.3%) |
| /profile calls | 1,932 → 1,192 (-38.3%) | 1,953 → 1,213 (-37.9%) | 1,932 → 1,192 (-38.3%) |

## macOS loopback controls

Each of 18 rounds starts 1.1.0 twice and 1.2.0 once. The control uses the same 1.1.0 executable in a new process. Each of the six launch orders runs three times. The [raw data](macos/control/) cover 86,400 timed requests. Each cell compares medians against the first baseline label and counts slower pairs. Launch order varies, so the baseline label can run last.

| Workload | Control wall | 1.2 wall | Control p95 | 1.2 p95 |
| --- | ---: | ---: | ---: | ---: |
| [/health × 1](macos/control/health-1/) | +0.4% (9/18) | +0.4% (11/18) | +1.1% (8/18) | -3.9% (9/18) |
| [/health × 8](macos/control/health-8/) | -5.6% (8/18) | +2.7% (9/18) | +0.3% (8/18) | +9.5% (9/18) |
| [/health × 32](macos/control/health-32/) | -2.7% (9/18) | -2.1% (10/18) | -5.4% (8/18) | -1.7% (10/18) |
| [/health × 128](macos/control/health-128/) | -6.8% (8/18) | +0.3% (13/18) | -9.8% (7/18) | -3.5% (11/18) |
| [/profile × 1](macos/control/profile-1/) | -5.3% (8/18) | -9.9% (7/18) | +0.6% (9/18) | -5.4% (8/18) |
| [/profile × 8](macos/control/profile-8/) | -5.8% (6/18) | -4.7% (6/18) | -8.4% (6/18) | -9.3% (7/18) |
| [/profile × 32](macos/control/profile-32/) | -6.3% (8/18) | -12.3% (8/18) | -4.0% (8/18) | -0.8% (10/18) |
| [/profile × 128](macos/control/profile-128/) | -7.7% (7/18) | -19.3% (6/18) | -7.1% (6/18) | -15.1% (5/18) |

Bold results meet the same 10% and 75% rule as the ordinary series. These diagnostics stay separate from the original 879 comparisons.

The baseline can vary between launches even when the two medians are close. Each gap below is the absolute difference between the two 1.1.0 measurements in a round divided by their mean. The table shows the median gap and counts rounds at or above 10% in either direction.

| Workload | Wall gap | Wall ≥ 10% | P95 gap | P95 ≥ 10% |
| --- | ---: | ---: | ---: | ---: |
| [/health × 1](macos/control/health-1/) | 14.6% | 12/18 | 8.1% | 8/18 |
| [/health × 8](macos/control/health-8/) | 15.6% | 12/18 | 23.2% | 12/18 |
| [/health × 32](macos/control/health-32/) | 9.5% | 9/18 | 12.2% | 11/18 |
| [/health × 128](macos/control/health-128/) | 21.4% | 13/18 | 23.2% | 13/18 |
| [/profile × 1](macos/control/profile-1/) | 10.5% | 9/18 | 13.8% | 14/18 |
| [/profile × 8](macos/control/profile-8/) | 20.4% | 14/18 | 14.2% | 11/18 |
| [/profile × 32](macos/control/profile-32/) | 18.0% | 15/18 | 24.9% | 12/18 |
| [/profile × 128](macos/control/profile-128/) | 19.6% | 15/18 | 20.0% | 13/18 |

All triples below use **1.1.0 / identical control / 1.2.0** in milliseconds. The first table shows medians over 18 rounds. Wall and CPU times cover batches of 200 requests. P95 ends at the last body byte. CPU clocks include user and system time.

| Workload | Wall | P95 | Server CPU | Client CPU |
| --- | ---: | ---: | ---: | ---: |
| [/health × 1](macos/control/health-1/) | 70.941 / 71.246 / 71.193 | 0.532 / 0.537 / 0.511 | 9.423 / 9.055 / 10.086 | 57.031 / 58.139 / 57.438 |
| [/health × 8](macos/control/health-8/) | 53.224 / 50.236 / 54.648 | 3.432 / 3.443 / 3.758 | 6.418 / 5.673 / 6.063 | 80.710 / 68.535 / 79.070 |
| [/health × 32](macos/control/health-32/) | 51.834 / 50.456 / 50.753 | 12.868 / 12.179 / 12.645 | 5.325 / 4.957 / 4.956 | 78.370 / 75.974 / 74.649 |
| [/health × 128](macos/control/health-128/) | 52.163 / 48.595 / 52.305 | 37.818 / 34.122 / 36.500 | 3.946 / 4.445 / 3.816 | 81.233 / 74.644 / 83.215 |
| [/profile × 1](macos/control/profile-1/) | 115.364 / 109.238 / 103.911 | 0.904 / 0.909 / 0.855 | 46.752 / 46.477 / 41.612 | 65.049 / 58.060 / 59.245 |
| [/profile × 8](macos/control/profile-8/) | 55.153 / 51.944 / 52.538 | 3.560 / 3.261 / 3.229 | 40.847 / 38.365 / 35.609 | 56.090 / 55.440 / 58.309 |
| [/profile × 32](macos/control/profile-32/) | 59.102 / 55.376 / 51.831 | 12.399 / 11.906 / 12.304 | 41.037 / 41.439 / 32.910 | 60.298 / 57.668 / 60.374 |
| [/profile × 128](macos/control/profile-128/) | 69.288 / 63.960 / 55.941 | 42.539 / 39.540 / 36.099 | 42.864 / 39.574 / 32.299 | 74.227 / 70.784 / 73.034 |

The next table shows mean client intervals per request across all 3,600 samples per label. Connect includes client setup. Headers include waiting and parsing. Overlapping requests and thread scheduling contribute to these intervals. Summing them cannot recover server CPU time.

| Workload | Connect | Send | Headers | Body | Cleanup |
| --- | ---: | ---: | ---: | ---: | ---: |
| [/health × 1](macos/control/health-1/) | 0.163 / 0.169 / 0.167 | 0.018 / 0.020 / 0.019 | 0.129 / 0.135 / 0.133 | 0.017 / 0.019 / 0.017 | 0.001 / 0.001 / 0.001 |
| [/health × 8](macos/control/health-8/) | 0.864 / 0.785 / 0.888 | 0.214 / 0.190 / 0.225 | 0.825 / 0.774 / 0.796 | 0.103 / 0.103 / 0.129 | 0.001 / 0.001 / 0.001 |
| [/health × 32](macos/control/health-32/) | 2.609 / 2.775 / 2.775 | 0.772 / 0.809 / 0.795 | 3.621 / 3.465 / 3.484 | 0.300 / 0.350 / 0.383 | 0.001 / 0.001 / 0.001 |
| [/health × 128](macos/control/health-128/) | 8.167 / 7.717 / 9.242 | 2.186 / 1.914 / 2.166 | 12.934 / 12.186 / 12.849 | 0.657 / 0.730 / 0.787 | 0.001 / 0.001 / 0.001 |
| [/profile × 1](macos/control/profile-1/) | 0.176 / 0.167 / 0.167 | 0.020 / 0.019 / 0.022 | 0.327 / 0.317 / 0.298 | 0.018 / 0.018 / 0.019 | 0.001 / 0.001 / 0.001 |
| [/profile × 8](macos/control/profile-8/) | 0.458 / 0.419 / 0.507 | 0.094 / 0.093 / 0.113 | 1.819 / 1.331 / 1.378 | 0.069 / 0.059 / 0.077 | 0.001 / 0.001 / 0.001 |
| [/profile × 32](macos/control/profile-32/) | 1.369 / 1.242 / 1.511 | 0.332 / 0.296 / 0.399 | 6.083 / 5.997 / 6.082 | 0.179 / 0.151 / 0.208 | 0.001 / 0.001 / 0.001 |
| [/profile × 128](macos/control/profile-128/) | 6.309 / 6.428 / 6.165 | 1.340 / 1.265 / 1.221 | 21.658 / 20.274 / 20.366 | 0.186 / 0.215 / 0.248 | 0.001 / 0.001 / 0.001 |

## Windows loopback checks

Twelve balanced rounds vary the order of the servers. The separate phase measurements use 18 rounds with a byte-identical copy of the baseline as a control.

| Route | Balanced p95 | Balanced wall time |
| --- | ---: | ---: |
| /health x1 | 15.729 → 15.781 (+0.3%) | 854.900 → 811.472 (-5.1%) |
| /health x8 | 19.490 → 18.319 (-6.0%) | 138.970 → 149.795 (+7.8%) |
| /profile x1 | 17.029 → 16.222 (-4.7%) | 857.278 → 872.535 (+1.8%) |
| /profile x8 | 25.974 → 26.105 (+0.5%) | 322.656 → 311.988 (-3.3%) |

| /health clients | 1.1.0 wall | 1.2.0 wall | 1.1.0 copy wall |
| --- | ---: | ---: | ---: |
| 1 | 661.660 | 735.026 | 691.337 |
| 8 | 139.980 | 128.169 | 114.611 |

## Local Linux experiment with one sequential client

The same client requests keep-alive in all three modes. The original server closes each connection. Only the last column of timings uses `serve_keep_alive`. The test checks socket identity on every request. Each p95 in milliseconds is the median of twelve rounds. These results are separate from the CI comparisons. [Local samples](keepalive.json)

| Route | 1.1.0 | 1.2.0 default | 1.2.0 persistent | vs 1.1.0 | vs 1.2.0 default |
| --- | ---: | ---: | ---: | ---: | ---: |
| /health | 0.097 | 0.083 | 0.057 | -41.2% | -31.3% |
| /profile | 0.162 | 0.145 | 0.102 | -37.2% | -29.7% |

## Effect of the last compiler changes

Each percentage is relative to 1.1.0 in its own job. The [previous run](previous/) used `53149b8` with tracing linked into every C11 executable. The current build links it on demand, batches incremental checks and preserves UTF-8 lengths through joins and trims. Different runners can contribute to the differences.

| Platform | Previous C11 build | Final C11 build | Previous edit | Final edit |
| --- | ---: | ---: | ---: | ---: |
| Linux x86-64 | +64.7% | +2.1% | +0.3% | -0.2% |
| Windows x86-64 | +301.0% | +1.5% | -0.9% | -0.6% |
| macOS ARM64 | +29.9% | +6.8% | +22.8% | -2.0% |

## Slowdown signals

7 series meet both criteria. The median increased at least 10% and at least 75% of the pairs were slower. This screen covers build, process, HTTP wall and p95 times. Related signals can reflect the same underlying workload. Small samples need confirmation.

| Platform | Suite | Workload | Metric | Change | Pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| windows | api | /health x1 | wall | +28.1% | 4 |
| macos | rust | utf8 | build | +12.0% | 6 |
| macos | host | race | build | +14.6% | 6 |
| macos | host | laps | build | +10.2% | 6 |
| macos | host | inspect | build | +12.5% | 6 |
| macos | api | /health x128 | wall | +18.1% | 4 |
| macos | api | /health x128 | p95 | +19.6% | 4 |

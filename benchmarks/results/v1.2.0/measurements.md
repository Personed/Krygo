# Paired measurements

[Interpretation](README.md) · [CSV](comparison.csv) · [Archive manifest](sources.json)

Each cell reads from 1.1.0 to the measured 1.2.0 build. Times are in milliseconds unless marked otherwise. Lower times are faster. Each percentage compares two medians on the same runner.

## Compiler and project checks

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Clean compiler build | 8,496.513 → 8,890.775 (+4.6%) | 13,277.172 → 15,921.096 (+19.9%) | 10,553.483 → 10,541.955 (-0.1%) |
| Compiler bytes | 1,709,592 → 1,637,024 (-4.2%) | 1,401,344 → 1,293,824 (-7.7%) | 1,372,496 → 1,450,400 (+5.7%) |
| Check 2,304 functions | 5.447 → 5.857 (+7.5%) | 23.363 → 23.792 (+1.8%) | 12.327 → 13.441 (+9.0%) |
| Unchanged graph | 0.940 → 0.964 (+2.6%) | 12.018 → 12.036 (+0.2%) | 6.531 → 6.950 (+6.4%) |
| Edit one function | 1.487 → 1.464 (-1.5%) | 15.951 → 15.997 (+0.3%) | 11.004 → 10.149 (-7.8%) |
| Graph cache bytes | 4,594 → 4,594 (0.0%) | 4,594 → 4,594 (0.0%) | 4,594 → 4,594 (0.0%) |
| 24-package cache bytes | 5,140 → 5,140 (0.0%) | 5,140 → 5,140 (0.0%) | 5,140 → 5,140 (0.0%) |

## Project commands

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| info | 1.302 → 1.333 (+2.4%) | 6.603 → 6.637 (+0.5%) | 4.711 → 4.815 (+2.2%) |
| check | 8.452 → 8.799 (+4.1%) | 13.627 → 13.659 (+0.2%) | 8.407 → 9.348 (+11.2%) |
| cold | 9.345 → 9.867 (+5.6%) | 18.744 → 18.848 (+0.6%) | 12.093 → 12.138 (+0.4%) |
| unchanged | 1.749 → 1.793 (+2.5%) | 7.594 → 7.704 (+1.4%) | 4.292 → 4.256 (-0.8%) |
| edited | 2.166 → 2.193 (+1.2%) | 10.307 → 10.247 (-0.6%) | 6.174 → 6.059 (-1.9%) |
| last | 2.227 → 2.254 (+1.2%) | 10.305 → 10.265 (-0.4%) | 6.442 → 6.520 (+1.2%) |
| buffer | 2.501 → 2.572 (+2.8%) | 10.298 → 10.282 (-0.2%) | 6.574 → 6.305 (-4.1%) |
| multiple | 2.260 → 2.240 (-0.9%) | 10.031 → 9.985 (-0.5%) | 6.254 → 6.225 (-0.5%) |
| interface | 9.374 → 9.891 (+5.5%) | 16.650 → 16.722 (+0.4%) | 8.445 → 8.571 (+1.5%) |
| symbols | 8.555 → 9.084 (+6.2%) | 14.302 → 14.482 (+1.3%) | 9.140 → 8.817 (-3.5%) |
| tree | 1.148 → 1.169 (+1.8%) | 5.589 → 5.572 (-0.3%) | 4.377 → 4.948 (+13.0%) |

## Execution and build time by backend

Geometric mean of workload median ratios. Each workload has equal weight within its suite. The Rust repeat used a second runner. The 720-race Vértice championship is a separate row.

| Suite · metric (programs) | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| rust · process (10) | -0.2% | +0.1% | -0.4% |
| rust · build (10) | +1.2% | +1.2% | +1.5% |
| repeat · process (10) | -0.5% | -0.1% | -1.9% |
| repeat · build (10) | +0.9% | +0.7% | -0.3% |
| host · process (10) | -0.9% | -1.3% | +2.4% |
| host · build (10) | +2.1% | +1.8% | +3.9% |
| native · process (4) | 0.0% | -0.1% | -0.3% |
| native · build (4) | +1.9% | +1.3% | +7.5% |
| vertice · process (1) | -11.1% | -11.4% | -9.6% |
| vertice · build (1) | -1.9% | -1.8% | +6.8% |
| large · process (2) | -1.6% | -0.3% | +2.9% |
| large · build (2) | +1.0% | +0.5% | +3.0% |

## Default Rust backend

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 5.156 → 5.015 (-2.7%) | 8.322 → 8.253 (-0.8%) | 10.141 → 10.732 (+5.8%) |
| fib | 2.341 → 2.266 (-3.2%) | 5.755 → 5.781 (+0.5%) | 8.933 → 8.427 (-5.7%) |
| primes | 45.526 → 45.311 (-0.5%) | 39.876 → 40.022 (+0.4%) | 52.537 → 47.514 (-9.6%) |
| laps | 7.783 → 7.881 (+1.3%) | 9.258 → 9.208 (-0.5%) | 13.285 → 14.146 (+6.5%) |
| utf8 | 14.651 → 14.902 (+1.7%) | 44.017 → 44.301 (+0.6%) | 23.938 → 24.479 (+2.3%) |
| list | 0.879 → 0.882 (+0.3%) | 5.021 → 4.980 (-0.8%) | 3.513 → 3.454 (-1.7%) |
| map | 1.094 → 1.100 (+0.6%) | 5.361 → 5.344 (-0.3%) | 3.549 → 3.556 (+0.2%) |
| strings | 8.890 → 8.372 (-5.8%) | 11.576 → 11.759 (+1.6%) | 16.160 → 16.109 (-0.3%) |
| gc | 4.778 → 5.135 (+7.5%) | 12.623 → 12.651 (+0.2%) | 9.388 → 9.704 (+3.4%) |
| inspect | 0.860 → 0.856 (-0.4%) | 5.059 → 5.090 (+0.6%) | 2.630 → 2.543 (-3.3%) |

[Linux x86-64 builds and sizes](linux/rust/summary.md) · [Windows x86-64 builds and sizes](windows/rust/summary.md) · [macOS ARM64 builds and sizes](macos/rust/summary.md)

## Rust on a second runner

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 5.239 → 5.133 (-2.0%) | 12.532 → 12.549 (+0.1%) | 10.432 → 9.760 (-6.4%) |
| primes | 45.504 → 45.425 (-0.2%) | 56.239 → 56.278 (+0.1%) | 46.150 → 44.654 (-3.2%) |
| gc | 4.977 → 5.105 (+2.6%) | 19.570 → 19.645 (+0.4%) | 15.292 → 14.411 (-5.8%) |
| list | 0.871 → 0.867 (-0.4%) | 7.907 → 7.857 (-0.6%) | 5.438 → 5.479 (+0.8%) |
| inspect | 0.863 → 0.872 (+1.1%) | 8.042 → 8.015 (-0.3%) | 5.333 → 5.187 (-2.7%) |
| fib | 2.354 → 2.282 (-3.1%) | 9.708 → 9.680 (-0.3%) | 7.512 → 7.519 (+0.1%) |
| map | 1.095 → 1.096 (+0.1%) | 8.215 → 8.179 (-0.4%) | 4.254 → 4.044 (-4.9%) |
| strings | 8.985 → 8.462 (-5.8%) | 17.952 → 17.971 (+0.1%) | 18.433 → 17.974 (-2.5%) |
| utf8 | 14.754 → 15.000 (+1.7%) | 41.165 → 41.808 (+1.6%) | 25.566 → 26.765 (+4.7%) |
| laps | 7.909 → 7.993 (+1.1%) | 15.247 → 15.018 (-1.5%) | 12.566 → 12.733 (+1.3%) |

[Linux x86-64 builds and sizes](linux/repeat/summary.md) · [Windows x86-64 builds and sizes](windows/repeat/summary.md) · [macOS ARM64 builds and sizes](macos/repeat/summary.md)

## C11

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 13.248 → 13.258 (+0.1%) | 14.847 → 14.786 (-0.4%) | 19.505 → 19.809 (+1.6%) |
| fib | 7.739 → 7.739 (0.0%) | 9.747 → 9.742 (-0.1%) | 11.357 → 11.696 (+3.0%) |
| primes | 67.233 → 67.160 (-0.1%) | 57.356 → 57.224 (-0.2%) | 67.191 → 73.194 (+8.9%) |
| laps | 13.075 → 13.308 (+1.8%) | 36.362 → 36.346 (0.0%) | 35.203 → 36.262 (+3.0%) |
| utf8 | 22.684 → 23.530 (+3.7%) | 22.574 → 22.650 (+0.3%) | 30.347 → 31.276 (+3.1%) |
| list | 0.999 → 1.036 (+3.7%) | 5.343 → 5.309 (-0.6%) | 2.915 → 3.589 (+23.1%) |
| map | 2.073 → 2.102 (+1.4%) | 5.791 → 5.762 (-0.5%) | 4.141 → 3.702 (-10.6%) |
| strings | 16.086 → 13.088 (-18.6%) | 16.122 → 14.296 (-11.3%) | 16.222 → 14.103 (-13.1%) |
| gc | 25.602 → 26.524 (+3.6%) | 23.211 → 23.665 (+2.0%) | 17.161 → 18.412 (+7.3%) |
| inspect | 0.896 → 0.877 (-2.1%) | 5.298 → 5.215 (-1.6%) | 2.063 → 2.105 (+2.0%) |

[Linux x86-64 builds and sizes](linux/host/summary.md) · [Windows x86-64 builds and sizes](windows/host/summary.md) · [macOS ARM64 builds and sizes](macos/host/summary.md)

## Direct native

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 9.792 → 9.795 (0.0%) | 11.609 → 11.592 (-0.2%) | 18.271 → 19.715 (+7.9%) |
| fib | 7.364 → 7.351 (-0.2%) | 8.870 → 8.811 (-0.7%) | 11.394 → 11.898 (+4.4%) |
| primes | 66.505 → 66.526 (0.0%) | 56.185 → 56.213 (0.0%) | 54.654 → 57.185 (+4.6%) |
| calls | 5.492 → 5.493 (0.0%) | 7.550 → 7.574 (+0.3%) | 10.581 → 8.880 (-16.1%) |

[Linux x86-64 builds and sizes](linux/native/summary.md) · [Windows x86-64 builds and sizes](windows/native/summary.md) · [macOS ARM64 builds and sizes](macos/native/summary.md)

## Vértice

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| vertice | 75.374 → 67.019 (-11.1%) | 95.352 → 84.451 (-11.4%) | 79.148 → 71.549 (-9.6%) |

[Linux x86-64 builds and sizes](linux/vertice/summary.md) · [Windows x86-64 builds and sizes](windows/vertice/summary.md) · [macOS ARM64 builds and sizes](macos/vertice/summary.md)

## 4,096 list entries

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| inspect | 0.865 → 0.861 (-0.5%) | 7.912 → 7.852 (-0.8%) | 3.921 → 3.852 (-1.8%) |
| list | 0.866 → 0.863 (-0.3%) | 7.811 → 7.808 (0.0%) | 3.543 → 3.558 (+0.4%) |

[Linux x86-64 builds and sizes](linux/original/summary.md) · [Windows x86-64 builds and sizes](windows/original/summary.md) · [macOS ARM64 builds and sizes](macos/original/summary.md)

## 2,097,152 list entries

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| inspect | 1.894 → 1.855 (-2.1%) | 8.959 → 8.935 (-0.3%) | 5.729 → 5.892 (+2.8%) |
| list | 4.334 → 4.287 (-1.1%) | 11.964 → 11.921 (-0.4%) | 12.955 → 13.347 (+3.0%) |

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
| [5283264](https://github.com/Personed/Krygo/actions/runs/50713689216) | [4](macos/api.json) | -6.0% (1/4) | -18.4% (1/4) | -13.6% (1/4) | 15 → 1 |
| [5283264](https://github.com/Personed/Krygo/actions/runs/50713689216) | [12](macos/confirmation/api.json) | +0.6% (7/12) | +23.7% (8/12) | +21.9% (8/12) | 15 → 1 |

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
| [5283264](https://github.com/Personed/Krygo/actions/runs/50713689216) | [4](macos/api.json) | +4.9% (3/4) | +20.6% (4/4) | 1932 → 1192 |
| [5283264](https://github.com/Personed/Krygo/actions/runs/50713689216) | [12](macos/confirmation/api.json) | -0.2% (5/12) | +0.9% (5/12) | 1932 → 1192 |

## macOS Rust build of race

Each runner builds fresh outputs for both compilers. Counts show slower pairs.

| Revision | Main runner | Second runner |
| --- | ---: | ---: |
| bc95044 | [-28.4% (1/6)](previous/macos/bc95044-rust.json) | [-4.2% (3/8)](previous/macos/bc95044-repeat.json) |
| c75532e | [+11.0% (5/6)](previous/macos/c75532e-rust.json) | [+4.3% (5/8)](previous/macos/c75532e-repeat.json) |
| 21601d3 | [+7.1% (4/6)](previous/macos/21601d3-rust.json) | [+3.2% (4/8)](previous/macos/21601d3-repeat.json) |
| 559f04d | [+7.8% (3/6)](previous/macos/559f04d-rust.json) | [-1.3% (4/8)](previous/macos/559f04d-repeat.json) |
| c1f46c2 | [-0.5% (2/6)](previous/macos/c1f46c2-rust.json) | [-5.4% (2/8)](previous/macos/c1f46c2-repeat.json) |
| 5283264 | [+1.7% (4/6)](macos/rust/samples.json) | [-5.8% (1/8)](macos/repeat/samples.json) |

## HTTP wall time across four rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 29.305 → 23.008 (-21.5%) | 1,046.284 → 920.377 (-12.0%) | 77.069 → 100.739 (+30.7%) |
| /health · 8 clients | 32.011 → 31.983 (-0.1%) | 130.723 → 137.047 (+4.8%) | 51.021 → 47.944 (-6.0%) |
| /health · 32 clients | 32.334 → 31.897 (-1.4%) | 75.929 → 75.914 (0.0%) | 47.654 → 38.866 (-18.4%) |
| /health · 128 clients | 35.333 → 35.169 (-0.5%) | 79.202 → 79.450 (+0.3%) | 54.805 → 54.218 (-1.1%) |
| /profile · 1 client | 40.137 → 38.549 (-4.0%) | 888.152 → 892.974 (+0.5%) | 111.296 → 108.161 (-2.8%) |
| /profile · 8 clients | 34.307 → 34.853 (+1.6%) | 341.100 → 301.206 (-11.7%) | 51.479 → 59.656 (+15.9%) |
| /profile · 32 clients | 33.944 → 33.380 (-1.7%) | 145.937 → 145.119 (-0.6%) | 54.865 → 55.467 (+1.1%) |
| /profile · 128 clients | 36.012 → 36.015 (0.0%) | 126.251 → 117.648 (-6.8%) | 57.274 → 60.108 (+4.9%) |

## HTTP p95 across four rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 0.156 → 0.126 (-19.5%) | 15.889 → 15.954 (+0.4%) | 0.575 → 0.744 (+29.5%) |
| /health · 8 clients | 1.962 → 1.892 (-3.6%) | 18.934 → 18.936 (0.0%) | 3.398 → 3.244 (-4.5%) |
| /health · 32 clients | 7.131 → 7.293 (+2.3%) | 17.065 → 16.747 (-1.9%) | 11.089 → 9.586 (-13.6%) |
| /health · 128 clients | 22.868 → 24.283 (+6.2%) | 55.122 → 55.715 (+1.1%) | 38.232 → 36.988 (-3.3%) |
| /profile · 1 client | 0.219 → 0.207 (-5.6%) | 19.230 → 18.084 (-6.0%) | 0.912 → 0.930 (+1.9%) |
| /profile · 8 clients | 1.921 → 2.055 (+7.0%) | 26.236 → 26.106 (-0.5%) | 3.074 → 3.870 (+25.9%) |
| /profile · 32 clients | 7.045 → 7.301 (+3.6%) | 26.734 → 27.255 (+1.9%) | 11.272 → 11.120 (-1.3%) |
| /profile · 128 clients | 23.784 → 24.268 (+2.0%) | 75.315 → 71.705 (-4.8%) | 33.986 → 40.999 (+20.6%) |

## HTTP throughput in requests per second

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 6,825 → 8,722 (+27.8%) | 191 → 218 (+13.8%) | 2,597 → 2,002 (-22.9%) |
| /health · 8 clients | 6,248 → 6,253 (+0.1%) | 1,531 → 1,465 (-4.3%) | 3,929 → 4,307 (+9.6%) |
| /health · 32 clients | 6,186 → 6,270 (+1.4%) | 2,634 → 2,635 (0.0%) | 4,223 → 5,163 (+22.3%) |
| /health · 128 clients | 5,660 → 5,687 (+0.5%) | 2,525 → 2,517 (-0.3%) | 3,649 → 3,703 (+1.5%) |
| /profile · 1 client | 4,987 → 5,190 (+4.1%) | 228 → 225 (-1.2%) | 1,797 → 1,862 (+3.6%) |
| /profile · 8 clients | 5,830 → 5,738 (-1.6%) | 587 → 664 (+13.2%) | 3,915 → 3,354 (-14.3%) |
| /profile · 32 clients | 5,893 → 5,992 (+1.7%) | 1,371 → 1,379 (+0.6%) | 3,647 → 3,627 (-0.6%) |
| /profile · 128 clients | 5,554 → 5,553 (0.0%) | 1,584 → 1,700 (+7.3%) | 3,548 → 3,329 (-6.2%) |

## HTTP wall time across twelve confirmation rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 26.886 → 29.218 (+8.7%) | 760.566 → 788.041 (+3.6%) | 56.666 → 62.360 (+10.0%) |
| /health · 8 clients | 32.044 → 32.167 (+0.4%) | 137.122 → 147.950 (+7.9%) | 45.137 → 45.392 (+0.6%) |
| /health · 32 clients | 32.188 → 32.163 (-0.1%) | 86.809 → 80.112 (-7.7%) | 44.128 → 54.582 (+23.7%) |
| /health · 128 clients | 35.964 → 35.661 (-0.8%) | 81.890 → 82.670 (+1.0%) | 48.758 → 48.425 (-0.7%) |
| /profile · 1 client | 42.307 → 38.116 (-9.9%) | 805.257 → 831.078 (+3.2%) | 104.847 → 102.539 (-2.2%) |
| /profile · 8 clients | 34.624 → 34.896 (+0.8%) | 337.772 → 297.865 (-11.8%) | 49.620 → 48.463 (-2.3%) |
| /profile · 32 clients | 33.883 → 34.191 (+0.9%) | 143.707 → 142.158 (-1.1%) | 52.470 → 47.258 (-9.9%) |
| /profile · 128 clients | 36.686 → 36.528 (-0.4%) | 124.980 → 116.700 (-6.6%) | 61.758 → 61.656 (-0.2%) |

## HTTP p95 across twelve confirmation rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 0.145 → 0.158 (+9.0%) | 15.857 → 15.928 (+0.5%) | 0.422 → 0.489 (+16.0%) |
| /health · 8 clients | 1.894 → 1.919 (+1.3%) | 17.916 → 21.249 (+18.6%) | 3.208 → 3.234 (+0.8%) |
| /health · 32 clients | 7.366 → 7.161 (-2.8%) | 18.562 → 18.019 (-2.9%) | 11.127 → 13.567 (+21.9%) |
| /health · 128 clients | 23.862 → 23.121 (-3.1%) | 57.514 → 58.422 (+1.6%) | 32.418 → 35.195 (+8.6%) |
| /profile · 1 client | 0.227 → 0.204 (-10.2%) | 17.217 → 16.541 (-3.9%) | 0.810 → 0.886 (+9.4%) |
| /profile · 8 clients | 1.949 → 1.962 (+0.7%) | 26.737 → 26.024 (-2.7%) | 3.123 → 3.063 (-1.9%) |
| /profile · 32 clients | 7.150 → 7.452 (+4.2%) | 26.708 → 26.513 (-0.7%) | 11.400 → 10.450 (-8.3%) |
| /profile · 128 clients | 24.506 → 23.845 (-2.7%) | 75.205 → 73.514 (-2.2%) | 38.070 → 38.424 (+0.9%) |

## HTTP startup and allocations

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| First response | 1.153 → 1.140 (-1.1%) | 20.251 → 25.962 (+28.2%) | 12.263 → 10.312 (-15.9%) |
| /health calls | 15 → 1 (-93.3%) | 15 → 1 (-93.3%) | 15 → 1 (-93.3%) |
| /profile calls | 1,932 → 1,192 (-38.3%) | 1,953 → 1,213 (-37.9%) | 1,932 → 1,192 (-38.3%) |

## Windows loopback checks

Twelve balanced rounds vary the order of the servers. The separate phase measurements use 18 rounds with a byte-identical copy of the baseline as a control.

| Route | Balanced p95 | Balanced wall time |
| --- | ---: | ---: |
| /health x1 | 15.933 → 15.914 (-0.1%) | 875.600 → 914.393 (+4.4%) |
| /health x8 | 23.875 → 24.595 (+3.0%) | 180.256 → 167.324 (-7.2%) |
| /profile x1 | 18.145 → 19.783 (+9.0%) | 893.887 → 892.793 (-0.1%) |
| /profile x8 | 26.785 → 26.840 (+0.2%) | 348.907 → 332.476 (-4.7%) |

| /health clients | 1.1.0 wall | 1.2.0 wall | 1.1.0 copy wall |
| --- | ---: | ---: | ---: |
| 1 | 693.840 | 744.942 | 769.624 |
| 8 | 128.205 | 122.026 | 125.418 |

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
| Linux x86-64 | +64.7% | +2.1% | +0.3% | -1.5% |
| Windows x86-64 | +301.0% | +1.8% | -0.9% | +0.3% |
| macOS ARM64 | +29.9% | +3.9% | +22.8% | -7.8% |

## Slowdown signals

12 series meet both criteria. The median increased at least 10% and at least 75% of the pairs were slower. This screen covers build, process, HTTP wall and p95 times. Related signals can reflect the same underlying workload. Small samples need confirmation.

| Platform | Suite | Workload | Metric | Change | Pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| windows | rebuild | compiler | build | +19.9% | 4 |
| macos | rust | map | build | +11.7% | 6 |
| macos | host | primes | build | +13.9% | 6 |
| macos | native | fib | build | +18.5% | 6 |
| macos | tools | check | process | +11.2% | 20 |
| macos | api | /health x1 | wall | +30.7% | 4 |
| macos | api | /health x1 | p95 | +29.5% | 4 |
| macos | api | /profile x8 | wall | +15.9% | 4 |
| macos | api | /profile x8 | p95 | +25.9% | 4 |
| macos | api | /profile x128 | p95 | +20.6% | 4 |
| macos | confirmation | /health x1 | wall | +10.0% | 12 |
| macos | confirmation | /health x1 | p95 | +16.0% | 12 |

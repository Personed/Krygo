# Paired measurements

[Interpretation](README.md) · [CSV](comparison.csv) · [Archive manifest](sources.json)

Each cell reads from 1.1.0 to the measured 1.2.0 build. Times are in milliseconds unless marked otherwise. Lower times are faster. Each percentage compares two medians on the same runner.

## Compiler and project checks

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Clean compiler build | 6,480.484 → 6,562.749 (+1.3%) | 11,000.326 → 11,947.534 (+8.6%) | 8,635.570 → 9,169.120 (+6.2%) |
| Compiler bytes | 1,709,592 → 1,636,576 (-4.3%) | 1,401,344 → 1,293,312 (-7.7%) | 1,372,496 → 1,450,400 (+5.7%) |
| Check 2,304 functions | 6.652 → 6.799 (+2.2%) | 23.846 → 24.062 (+0.9%) | 12.638 → 14.320 (+13.3%) |
| Unchanged graph | 1.304 → 1.329 (+1.9%) | 14.653 → 14.638 (-0.1%) | 5.992 → 6.323 (+5.5%) |
| Edit one function | 1.968 → 1.949 (-1.0%) | 19.080 → 18.806 (-1.4%) | 8.099 → 8.230 (+1.6%) |
| Graph cache bytes | 4,594 → 4,594 (0.0%) | 4,594 → 4,594 (0.0%) | 4,594 → 4,594 (0.0%) |
| 24-package cache bytes | 5,140 → 5,140 (0.0%) | 5,140 → 5,140 (0.0%) | 5,140 → 5,140 (0.0%) |

## Project commands

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| info | 0.706 → 0.719 (+1.9%) | 9.729 → 9.781 (+0.5%) | 3.229 → 3.210 (-0.6%) |
| check | 5.047 → 5.515 (+9.3%) | 19.019 → 19.467 (+2.4%) | 6.421 → 6.565 (+2.2%) |
| cold | 5.777 → 6.268 (+8.5%) | 23.279 → 23.663 (+1.6%) | 9.114 → 9.308 (+2.1%) |
| unchanged | 0.932 → 0.943 (+1.3%) | 10.559 → 10.616 (+0.5%) | 3.583 → 3.531 (-1.5%) |
| edited | 1.201 → 1.207 (+0.5%) | 13.544 → 13.533 (-0.1%) | 4.590 → 4.647 (+1.2%) |
| last | 1.270 → 1.276 (+0.5%) | 13.499 → 13.584 (+0.6%) | 4.335 → 4.351 (+0.4%) |
| buffer | 1.456 → 1.489 (+2.3%) | 14.476 → 14.533 (+0.4%) | 4.202 → 4.153 (-1.2%) |
| multiple | 1.259 → 1.262 (+0.3%) | 13.994 → 13.941 (-0.4%) | 4.124 → 4.106 (-0.4%) |
| interface | 5.708 → 6.163 (+8.0%) | 29.872 → 30.330 (+1.5%) | 8.380 → 8.529 (+1.8%) |
| symbols | 5.221 → 5.892 (+12.9%) | 24.724 → 23.036 (-6.8%) | 7.190 → 7.164 (-0.4%) |
| tree | 0.654 → 0.660 (+0.9%) | 8.313 → 8.253 (-0.7%) | 2.747 → 2.744 (-0.1%) |

## Execution and build time by backend

Geometric mean of workload median ratios. Each workload has equal weight within its suite. The Rust repeat used a second runner. The 720-race Vértice championship is a separate row.

| Suite · metric (programs) | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| rust · process (10) | -0.1% | +0.1% | +2.3% |
| rust · build (10) | +0.9% | +1.1% | +1.4% |
| repeat · process (10) | -0.2% | -0.3% | +0.5% |
| repeat · build (10) | +0.9% | +0.7% | +1.2% |
| host · process (10) | -0.7% | -1.0% | +2.5% |
| host · build (10) | +1.9% | +1.2% | +0.8% |
| native · process (4) | -0.1% | +0.2% | +7.7% |
| native · build (4) | +3.0% | +0.8% | -6.1% |
| vertice · process (1) | -11.7% | -8.7% | -15.5% |
| vertice · build (1) | -1.5% | -2.8% | -2.7% |
| large · process (2) | 0.0% | -0.4% | +2.5% |
| large · build (2) | +0.7% | +0.3% | +16.1% |

## Default Rust backend

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 4.260 → 4.258 (0.0%) | 11.005 → 11.008 (0.0%) | 7.474 → 8.119 (+8.6%) |
| fib | 1.910 → 1.869 (-2.1%) | 7.738 → 7.794 (+0.7%) | 6.226 → 6.664 (+7.0%) |
| primes | 38.189 → 38.178 (0.0%) | 51.492 → 51.402 (-0.2%) | 41.232 → 41.436 (+0.5%) |
| laps | 6.137 → 6.152 (+0.2%) | 13.039 → 12.996 (-0.3%) | 14.383 → 14.012 (-2.6%) |
| utf8 | 10.931 → 11.017 (+0.8%) | 48.138 → 48.576 (+0.9%) | 22.573 → 21.942 (-2.8%) |
| list | 0.587 → 0.592 (+0.8%) | 6.346 → 6.280 (-1.0%) | 2.934 → 3.031 (+3.3%) |
| map | 0.769 → 0.770 (+0.2%) | 6.881 → 6.836 (-0.7%) | 3.059 → 3.189 (+4.3%) |
| strings | 5.920 → 5.905 (-0.3%) | 16.381 → 16.423 (+0.3%) | 15.534 → 16.008 (+3.1%) |
| gc | 3.636 → 3.618 (-0.5%) | 17.527 → 17.766 (+1.4%) | 7.743 → 7.782 (+0.5%) |
| inspect | 0.593 → 0.592 (-0.2%) | 6.639 → 6.653 (+0.2%) | 2.528 → 2.571 (+1.7%) |

[Linux x86-64 builds and sizes](linux/rust/summary.md) · [Windows x86-64 builds and sizes](windows/rust/summary.md) · [macOS ARM64 builds and sizes](macos/rust/summary.md)

## Rust on a second runner

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 4.615 → 4.653 (+0.8%) | 9.926 → 9.995 (+0.7%) | 9.517 → 8.839 (-7.1%) |
| primes | 39.847 → 39.784 (-0.2%) | 45.894 → 45.805 (-0.2%) | 42.229 → 37.902 (-10.2%) |
| gc | 4.020 → 4.014 (-0.1%) | 16.555 → 16.620 (+0.4%) | 13.812 → 15.614 (+13.0%) |
| list | 0.730 → 0.727 (-0.4%) | 6.288 → 6.225 (-1.0%) | 5.770 → 5.731 (-0.7%) |
| inspect | 0.722 → 0.722 (0.0%) | 6.384 → 6.337 (-0.7%) | 4.120 → 4.262 (+3.4%) |
| fib | 1.833 → 1.787 (-2.5%) | 7.747 → 7.829 (+1.1%) | 5.884 → 5.927 (+0.7%) |
| map | 0.907 → 0.906 (-0.1%) | 6.473 → 6.433 (-0.6%) | 3.834 → 3.813 (-0.6%) |
| strings | 6.512 → 6.542 (+0.5%) | 15.695 → 15.672 (-0.1%) | 14.778 → 14.540 (-1.6%) |
| utf8 | 11.372 → 11.466 (+0.8%) | 31.619 → 31.768 (+0.5%) | 27.232 → 30.095 (+10.5%) |
| laps | 6.168 → 6.133 (-0.6%) | 11.831 → 11.533 (-2.5%) | 16.026 → 15.935 (-0.6%) |

[Linux x86-64 builds and sizes](linux/repeat/summary.md) · [Windows x86-64 builds and sizes](windows/repeat/summary.md) · [macOS ARM64 builds and sizes](macos/repeat/summary.md)

## C11

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 11.899 → 11.891 (-0.1%) | 19.109 → 19.294 (+1.0%) | 23.333 → 24.087 (+3.2%) |
| fib | 5.462 → 5.463 (0.0%) | 12.858 → 12.873 (+0.1%) | 18.956 → 19.581 (+3.3%) |
| primes | 55.900 → 55.916 (0.0%) | 73.591 → 73.904 (+0.4%) | 60.281 → 59.235 (-1.7%) |
| laps | 9.450 → 9.422 (-0.3%) | 36.938 → 37.105 (+0.5%) | 18.252 → 18.708 (+2.5%) |
| utf8 | 16.704 → 16.532 (-1.0%) | 35.162 → 35.871 (+2.0%) | 23.508 → 24.328 (+3.5%) |
| list | 0.693 → 0.701 (+1.2%) | 6.793 → 6.822 (+0.4%) | 3.847 → 4.403 (+14.5%) |
| map | 2.473 → 2.604 (+5.3%) | 7.392 → 7.441 (+0.7%) | 3.565 → 3.664 (+2.8%) |
| strings | 11.503 → 9.842 (-14.4%) | 24.047 → 20.612 (-14.3%) | 18.274 → 16.237 (-11.1%) |
| gc | 19.164 → 20.020 (+4.5%) | 36.247 → 36.727 (+1.3%) | 16.660 → 16.902 (+1.5%) |
| inspect | 0.593 → 0.586 (-1.2%) | 6.770 → 6.722 (-0.7%) | 3.779 → 4.090 (+8.2%) |

[Linux x86-64 builds and sizes](linux/host/summary.md) · [Windows x86-64 builds and sizes](windows/host/summary.md) · [macOS ARM64 builds and sizes](macos/host/summary.md)

## Direct native

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 13.287 → 13.283 (0.0%) | 14.539 → 14.666 (+0.9%) | 15.730 → 17.030 (+8.3%) |
| fib | 5.175 → 5.172 (-0.1%) | 11.926 → 12.069 (+1.2%) | 9.691 → 10.336 (+6.7%) |
| primes | 56.027 → 55.934 (-0.2%) | 70.809 → 70.831 (0.0%) | 53.857 → 58.470 (+8.6%) |
| calls | 4.124 → 4.120 (-0.1%) | 10.330 → 10.210 (-1.2%) | 13.474 → 14.443 (+7.2%) |

[Linux x86-64 builds and sizes](linux/native/summary.md) · [Windows x86-64 builds and sizes](windows/native/summary.md) · [macOS ARM64 builds and sizes](macos/native/summary.md)

## Vértice

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| vertice | 50.613 → 44.712 (-11.7%) | 139.720 → 127.611 (-8.7%) | 61.734 → 52.154 (-15.5%) |

[Linux x86-64 builds and sizes](linux/vertice/summary.md) · [Windows x86-64 builds and sizes](windows/vertice/summary.md) · [macOS ARM64 builds and sizes](macos/vertice/summary.md)

## 4,096 list entries

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| inspect | 0.728 → 0.723 (-0.7%) | 6.197 → 6.204 (+0.1%) | 4.463 → 4.703 (+5.4%) |
| list | 0.714 → 0.714 (0.0%) | 6.151 → 6.124 (-0.4%) | 6.595 → 6.209 (-5.9%) |

[Linux x86-64 builds and sizes](linux/original/summary.md) · [Windows x86-64 builds and sizes](windows/original/summary.md) · [macOS ARM64 builds and sizes](macos/original/summary.md)

## 2,097,152 list entries

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| inspect | 1.562 → 1.564 (+0.1%) | 7.153 → 7.098 (-0.8%) | 7.837 → 8.668 (+10.6%) |
| list | 3.717 → 3.712 (-0.1%) | 9.326 → 9.319 (-0.1%) | 13.740 → 13.051 (-5.0%) |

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
| [559f04d](https://github.com/Personed/Krygo/actions/runs/50711694653) | [4](macos/api.json) | -6.3% (1/4) | -3.1% (1/4) | +3.5% (1/4) | 15 → 5 |
| [559f04d](https://github.com/Personed/Krygo/actions/runs/50711694653) | [12](macos/confirmation/api.json) | +8.1% (7/12) | +3.0% (6/12) | +6.3% (6/12) | 15 → 5 |

## macOS profile at 128 clients

The first two revisions stopped at 32 clients in the twelve-round test. Since 21601d3, both series include 128 clients. Counts show slower pairs.

| Revision | Rounds | Wall | P95 | Allocation calls |
| --- | ---: | ---: | ---: | ---: |
| [bc95044](https://github.com/Personed/Krygo/actions/runs/50705574883) | [4](previous/macos/bc95044.json) | +21.2% (3/4) | +46.6% (3/4) | 1932 → 1922 |
| [c75532e](https://github.com/Personed/Krygo/actions/runs/50706830851) | [4](previous/macos/c75532e.json) | +10.8% (3/4) | +24.5% (3/4) | 1932 → 1922 |
| [21601d3](https://github.com/Personed/Krygo/actions/runs/50711026463) | [4](previous/macos/21601d3.json) | -13.0% (1/4) | -11.3% (1/4) | 1932 → 1508 |
| [21601d3](https://github.com/Personed/Krygo/actions/runs/50711026463) | [12](previous/macos/21601d3-confirmation.json) | +10.0% (8/12) | +22.2% (9/12) | 1932 → 1508 |
| [559f04d](https://github.com/Personed/Krygo/actions/runs/50711694653) | [4](macos/api.json) | +6.6% (2/4) | +1.0% (3/4) | 1932 → 1196 |
| [559f04d](https://github.com/Personed/Krygo/actions/runs/50711694653) | [12](macos/confirmation/api.json) | +4.5% (4/12) | +2.1% (5/12) | 1932 → 1196 |

## macOS Rust build of race

Each runner builds fresh outputs for both compilers. Counts show slower pairs.

| Revision | Main runner | Second runner |
| --- | ---: | ---: |
| bc95044 | [-28.4% (1/6)](previous/macos/bc95044-rust.json) | [-4.2% (3/8)](previous/macos/bc95044-repeat.json) |
| c75532e | [+11.0% (5/6)](previous/macos/c75532e-rust.json) | [+4.3% (5/8)](previous/macos/c75532e-repeat.json) |
| 21601d3 | [+7.1% (4/6)](previous/macos/21601d3-rust.json) | [+3.2% (4/8)](previous/macos/21601d3-repeat.json) |
| 559f04d | [+7.8% (3/6)](macos/rust/samples.json) | [-1.3% (4/8)](macos/repeat/samples.json) |

## HTTP wall time across four rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 28.411 → 29.143 (+2.6%) | 408.185 → 689.704 (+69.0%) | 67.108 → 69.986 (+4.3%) |
| /health · 8 clients | 29.157 → 28.987 (-0.6%) | 110.150 → 111.014 (+0.8%) | 54.680 → 51.259 (-6.3%) |
| /health · 32 clients | 29.383 → 29.528 (+0.5%) | 90.373 → 90.846 (+0.5%) | 48.778 → 47.286 (-3.1%) |
| /health · 128 clients | 30.839 → 31.429 (+1.9%) | 96.496 → 96.849 (+0.4%) | 48.445 → 54.025 (+11.5%) |
| /profile · 1 client | 41.297 → 37.923 (-8.2%) | 573.792 → 626.798 (+9.2%) | 108.226 → 99.377 (-8.2%) |
| /profile · 8 clients | 31.610 → 32.191 (+1.8%) | 348.921 → 327.724 (-6.1%) | 58.735 → 45.378 (-22.7%) |
| /profile · 32 clients | 32.378 → 31.383 (-3.1%) | 154.075 → 152.667 (-0.9%) | 53.772 → 49.650 (-7.7%) |
| /profile · 128 clients | 34.374 → 33.460 (-2.7%) | 150.918 → 147.476 (-2.3%) | 60.135 → 64.115 (+6.6%) |

## HTTP p95 across four rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 0.152 → 0.181 (+19.5%) | 15.283 → 16.035 (+4.9%) | 0.504 → 0.502 (-0.4%) |
| /health · 8 clients | 1.682 → 1.651 (-1.8%) | 5.901 → 11.012 (+86.6%) | 3.835 → 3.406 (-11.2%) |
| /health · 32 clients | 6.335 → 6.420 (+1.3%) | 18.988 → 19.474 (+2.6%) | 11.586 → 11.988 (+3.5%) |
| /health · 128 clients | 21.612 → 22.026 (+1.9%) | 67.524 → 67.301 (-0.3%) | 35.202 → 38.213 (+8.6%) |
| /profile · 1 client | 0.230 → 0.219 (-4.9%) | 16.265 → 17.081 (+5.0%) | 0.920 → 0.832 (-9.5%) |
| /profile · 8 clients | 1.903 → 1.861 (-2.2%) | 26.577 → 26.192 (-1.4%) | 3.460 → 2.898 (-16.2%) |
| /profile · 32 clients | 6.723 → 6.796 (+1.1%) | 27.238 → 27.489 (+0.9%) | 11.297 → 11.029 (-2.4%) |
| /profile · 128 clients | 23.366 → 23.774 (+1.7%) | 91.167 → 87.784 (-3.7%) | 34.615 → 34.946 (+1.0%) |

## HTTP throughput in requests per second

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 7,040 → 6,890 (-2.1%) | 490 → 290 (-40.8%) | 2,983 → 2,858 (-4.2%) |
| /health · 8 clients | 6,861 → 6,900 (+0.6%) | 1,816 → 1,815 (0.0%) | 3,661 → 3,908 (+6.8%) |
| /health · 32 clients | 6,807 → 6,773 (-0.5%) | 2,213 → 2,202 (-0.5%) | 4,148 → 4,262 (+2.7%) |
| /health · 128 clients | 6,487 → 6,364 (-1.9%) | 2,073 → 2,065 (-0.4%) | 4,132 → 3,705 (-10.3%) |
| /profile · 1 client | 4,852 → 5,291 (+9.0%) | 349 → 320 (-8.2%) | 1,848 → 2,015 (+9.0%) |
| /profile · 8 clients | 6,328 → 6,213 (-1.8%) | 573 → 610 (+6.5%) | 3,430 → 4,408 (+28.5%) |
| /profile · 32 clients | 6,177 → 6,374 (+3.2%) | 1,298 → 1,310 (+0.9%) | 3,761 → 4,035 (+7.3%) |
| /profile · 128 clients | 5,818 → 5,978 (+2.7%) | 1,325 → 1,357 (+2.4%) | 3,326 → 3,141 (-5.6%) |

## HTTP wall time across twelve confirmation rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 27.061 → 27.270 (+0.8%) | 588.307 → 548.141 (-6.8%) | 63.955 → 64.083 (+0.2%) |
| /health · 8 clients | 28.388 → 28.936 (+1.9%) | 133.630 → 124.448 (-6.9%) | 45.338 → 49.024 (+8.1%) |
| /health · 32 clients | 28.714 → 29.220 (+1.8%) | 94.116 → 91.937 (-2.3%) | 46.605 → 48.012 (+3.0%) |
| /health · 128 clients | 30.627 → 30.714 (+0.3%) | 96.991 → 97.832 (+0.9%) | 45.303 → 49.356 (+8.9%) |
| /profile · 1 client | 43.061 → 39.003 (-9.4%) | 562.291 → 599.265 (+6.6%) | 108.907 → 99.645 (-8.5%) |
| /profile · 8 clients | 31.048 → 30.978 (-0.2%) | 365.216 → 329.099 (-9.9%) | 51.263 → 51.182 (-0.2%) |
| /profile · 32 clients | 32.562 → 32.080 (-1.5%) | 155.357 → 156.057 (+0.5%) | 54.344 → 55.500 (+2.1%) |
| /profile · 128 clients | 34.769 → 32.611 (-6.2%) | 150.211 → 147.123 (-2.1%) | 62.891 → 65.724 (+4.5%) |

## HTTP p95 across twelve confirmation rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 0.145 → 0.147 (+1.9%) | 15.921 → 15.844 (-0.5%) | 0.467 → 0.493 (+5.5%) |
| /health · 8 clients | 1.604 → 1.651 (+2.9%) | 15.446 → 14.725 (-4.7%) | 3.070 → 3.237 (+5.5%) |
| /health · 32 clients | 6.352 → 6.443 (+1.4%) | 20.540 → 19.972 (-2.8%) | 11.070 → 11.771 (+6.3%) |
| /health · 128 clients | 21.665 → 20.971 (-3.2%) | 68.670 → 67.814 (-1.2%) | 30.362 → 36.122 (+19.0%) |
| /profile · 1 client | 0.241 → 0.215 (-10.8%) | 15.986 → 16.556 (+3.6%) | 0.891 → 0.812 (-8.8%) |
| /profile · 8 clients | 2.033 → 1.882 (-7.4%) | 26.651 → 26.086 (-2.1%) | 3.212 → 3.180 (-1.0%) |
| /profile · 32 clients | 6.765 → 7.104 (+5.0%) | 27.732 → 26.487 (-4.5%) | 11.308 → 11.150 (-1.4%) |
| /profile · 128 clients | 23.185 → 23.559 (+1.6%) | 92.743 → 89.144 (-3.9%) | 38.216 → 39.003 (+2.1%) |

## HTTP startup and allocations

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| First response | 1.468 → 1.301 (-11.4%) | 25.730 → 25.205 (-2.0%) | 7.531 → 7.972 (+5.9%) |
| /health calls | 15 → 5 (-66.7%) | 15 → 5 (-66.7%) | 15 → 5 (-66.7%) |
| /profile calls | 1,932 → 1,196 (-38.1%) | 1,953 → 1,217 (-37.7%) | 1,932 → 1,196 (-38.1%) |

## Windows loopback checks

Twelve balanced rounds vary the order of the servers. The separate phase measurements use 18 rounds with a byte-identical copy of the baseline as a control.

| Route | Balanced p95 | Balanced wall time |
| --- | ---: | ---: |
| /health x1 | 15.895 → 15.942 (+0.3%) | 732.206 → 735.031 (+0.4%) |
| /health x8 | 20.747 → 22.649 (+9.2%) | 163.613 → 160.112 (-2.1%) |
| /profile x1 | 18.264 → 20.149 (+10.3%) | 772.137 → 782.763 (+1.4%) |
| /profile x8 | 26.405 → 26.287 (-0.4%) | 350.821 → 341.424 (-2.7%) |

| /health clients | 1.1.0 wall | 1.2.0 wall | 1.1.0 copy wall |
| --- | ---: | ---: | ---: |
| 1 | 561.605 | 568.610 | 610.135 |
| 8 | 127.634 | 120.291 | 122.951 |

## Local Linux experiment with one sequential client

The same client requests keep-alive in all three modes. The original server closes each connection. Only the last column of timings uses `serve_keep_alive`. The test checks socket identity on every request. Each p95 in milliseconds is the median of twelve rounds. These results are separate from the CI comparisons. [Local samples](keepalive.json)

| Route | 1.1.0 | 1.2.0 default | 1.2.0 persistent | vs 1.1.0 | vs 1.2.0 default |
| --- | ---: | ---: | ---: | ---: | ---: |
| /health | 0.098 | 0.086 | 0.053 | -46.5% | -38.6% |
| /profile | 0.175 | 0.158 | 0.115 | -34.0% | -27.1% |

## Effect of the last compiler changes

Each percentage is relative to 1.1.0 in its own job. The [previous run](previous/) used `53149b8` with tracing linked into every C11 executable. The current build links it on demand, batches incremental checks and preserves UTF-8 lengths through joins and trims. Different runners can contribute to the differences.

| Platform | Previous C11 build | Final C11 build | Previous edit | Final edit |
| --- | ---: | ---: | ---: | ---: |
| Linux x86-64 | +64.7% | +1.9% | +0.3% | -1.0% |
| Windows x86-64 | +301.0% | +1.2% | -0.9% | -1.4% |
| macOS ARM64 | +29.9% | +0.8% | +22.8% | +1.6% |

## Slowdown signals

5 series meet both criteria. The median increased at least 10% and at least 75% of the pairs were slower. This screen covers build, process, HTTP wall and p95 times. Related signals can reflect the same underlying workload. Small samples need confirmation.

| Platform | Suite | Workload | Metric | Change | Pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| linux | tools | symbols | process | +12.9% | 20 |
| windows | api | /health x1 | wall | +69.0% | 4 |
| macos | host | strings | build | +15.8% | 6 |
| macos | large | list | build | +26.0% | 6 |
| macos | confirmation | /health x128 | p95 | +19.0% | 12 |

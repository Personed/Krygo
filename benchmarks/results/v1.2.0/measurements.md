# Paired measurements

[Interpretation](README.md) · [CSV](comparison.csv) · [Archive manifest](sources.json)

Each cell reads from 1.1.0 to the 1.2.0 candidate. Times are in milliseconds unless marked otherwise. Lower times are faster. Each percentage compares two medians on the same runner.

## Compiler and project checks

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Clean compiler build | 5,114.030 → 5,065.848 (-0.9%) | 11,749.045 → 12,300.575 (+4.7%) | 10,963.042 → 12,353.654 (+12.7%) |
| Compiler bytes | 1,709,592 → 1,634,376 (-4.4%) | 1,401,344 → 1,290,752 (-7.9%) | 1,372,496 → 1,431,856 (+4.3%) |
| Check 2,304 functions | 9.224 → 9.608 (+4.2%) | 19.772 → 20.446 (+3.4%) | 15.620 → 14.868 (-4.8%) |
| Unchanged graph | 1.766 → 1.814 (+2.7%) | 10.486 → 10.511 (+0.2%) | 5.812 → 5.698 (-2.0%) |
| Edit one function | 2.397 → 2.434 (+1.5%) | 13.376 → 13.226 (-1.1%) | 7.125 → 7.030 (-1.3%) |
| Graph cache bytes | 4,594 → 4,594 (0.0%) | 4,594 → 4,594 (0.0%) | 4,594 → 4,594 (0.0%) |
| 24-package cache bytes | 5,140 → 5,140 (0.0%) | 5,140 → 5,140 (0.0%) | 5,140 → 5,140 (0.0%) |

## Project commands

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| info | 1.144 → 1.149 (+0.4%) | 8.560 → 8.623 (+0.7%) | 4.769 → 4.641 (-2.7%) |
| check | 7.336 → 7.548 (+2.9%) | 17.109 → 17.319 (+1.2%) | 9.223 → 9.386 (+1.8%) |
| cold | 8.476 → 8.783 (+3.6%) | 20.504 → 21.296 (+3.9%) | 11.153 → 11.873 (+6.5%) |
| unchanged | 1.541 → 1.570 (+1.9%) | 9.511 → 9.553 (+0.4%) | 5.687 → 5.584 (-1.8%) |
| edited | 1.976 → 1.994 (+0.9%) | 11.846 → 11.758 (-0.7%) | 6.123 → 6.443 (+5.2%) |
| last | 2.073 → 2.081 (+0.4%) | 11.682 → 11.654 (-0.2%) | 7.222 → 6.915 (-4.3%) |
| buffer | 2.294 → 2.331 (+1.6%) | 12.323 → 12.222 (-0.8%) | 6.560 → 6.246 (-4.8%) |
| multiple | 2.058 → 2.069 (+0.5%) | 12.012 → 11.970 (-0.3%) | 6.418 → 6.546 (+2.0%) |
| interface | 8.355 → 8.729 (+4.5%) | 19.760 → 20.141 (+1.9%) | 11.443 → 11.689 (+2.1%) |
| symbols | 7.706 → 7.922 (+2.8%) | 18.325 → 18.426 (+0.5%) | 11.979 → 10.633 (-11.2%) |
| tree | 1.142 → 1.142 (0.0%) | 6.860 → 6.845 (-0.2%) | 4.432 → 4.471 (+0.9%) |

## Execution and build time by backend

Geometric mean of workload median ratios. Each workload has equal weight within its suite. The Rust repeat used a second runner. The 720-race Vértice championship is a separate row.

| Suite · metric (programs) | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| rust · process (10) | +0.3% | -0.1% | +1.9% |
| rust · build (10) | +2.6% | +2.1% | -3.7% |
| repeat · process (10) | +1.9% | 0.0% | +1.6% |
| repeat · build (10) | +2.2% | +1.2% | +0.7% |
| host · process (10) | -1.3% | -1.4% | -0.7% |
| host · build (10) | +2.1% | +1.2% | +4.1% |
| native · process (4) | 0.0% | 0.0% | +1.1% |
| native · build (4) | +2.7% | +0.8% | -1.2% |
| vertice · process (1) | +7.3% | -0.4% | -3.8% |
| vertice · build (1) | +3.0% | +3.8% | +9.7% |
| large · process (2) | -0.5% | -0.3% | +6.8% |
| large · build (2) | +2.3% | +2.4% | +5.1% |

## Default Rust backend

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 4.643 → 4.653 (+0.2%) | 9.924 → 9.950 (+0.3%) | 10.010 → 10.039 (+0.3%) |
| fib | 1.862 → 1.882 (+1.1%) | 7.016 → 7.083 (+1.0%) | 6.348 → 7.812 (+23.1%) |
| primes | 39.974 → 40.085 (+0.3%) | 45.805 → 45.828 (+0.1%) | 41.472 → 48.113 (+16.0%) |
| laps | 6.216 → 6.219 (+0.1%) | 11.639 → 11.589 (-0.4%) | 18.872 → 18.366 (-2.7%) |
| utf8 | 11.425 → 11.670 (+2.1%) | 43.076 → 43.106 (+0.1%) | 24.594 → 24.672 (+0.3%) |
| list | 0.739 → 0.734 (-0.6%) | 6.024 → 5.937 (-1.4%) | 3.861 → 3.742 (-3.1%) |
| map | 0.923 → 0.917 (-0.6%) | 6.364 → 6.419 (+0.9%) | 3.892 → 3.667 (-5.8%) |
| strings | 6.571 → 6.594 (+0.3%) | 14.868 → 14.717 (-1.0%) | 18.600 → 18.511 (-0.5%) |
| gc | 4.060 → 4.034 (-0.6%) | 16.073 → 16.032 (-0.3%) | 12.080 → 11.938 (-1.2%) |
| inspect | 0.710 → 0.713 (+0.5%) | 6.004 → 5.998 (-0.1%) | 3.719 → 3.591 (-3.4%) |

[Linux x86-64 builds and sizes](linux/rust/summary.md) · [Windows x86-64 builds and sizes](windows/rust/summary.md) · [macOS ARM64 builds and sizes](macos/rust/summary.md)

## Rust on a second runner

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 3.656 → 3.663 (+0.2%) | 11.431 → 11.507 (+0.7%) | 9.969 → 9.159 (-8.1%) |
| primes | 33.060 → 33.277 (+0.7%) | 46.771 → 46.848 (+0.2%) | 53.422 → 56.397 (+5.6%) |
| gc | 3.134 → 3.140 (+0.2%) | 17.202 → 17.422 (+1.3%) | 15.242 → 16.545 (+8.5%) |
| list | 0.642 → 0.644 (+0.2%) | 6.864 → 6.826 (-0.6%) | 4.189 → 4.634 (+10.6%) |
| inspect | 0.639 → 0.641 (+0.3%) | 6.356 → 6.381 (+0.4%) | 5.963 → 6.471 (+8.5%) |
| fib | 1.336 → 1.419 (+6.2%) | 7.932 → 7.919 (-0.2%) | 7.131 → 7.317 (+2.6%) |
| map | 0.795 → 0.786 (-1.1%) | 7.081 → 7.077 (-0.1%) | 4.506 → 4.403 (-2.3%) |
| strings | 4.462 → 4.463 (0.0%) | 15.514 → 15.361 (-1.0%) | 20.465 → 19.273 (-5.8%) |
| utf8 | 7.832 → 8.832 (+12.8%) | 30.954 → 30.986 (+0.1%) | 31.615 → 28.572 (-9.6%) |
| laps | 5.283 → 5.313 (+0.6%) | 11.880 → 11.827 (-0.4%) | 16.685 → 18.104 (+8.5%) |

[Linux x86-64 builds and sizes](linux/repeat/summary.md) · [Windows x86-64 builds and sizes](windows/repeat/summary.md) · [macOS ARM64 builds and sizes](macos/repeat/summary.md)

## C11

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 10.840 → 10.842 (0.0%) | 16.944 → 16.972 (+0.2%) | 16.770 → 16.973 (+1.2%) |
| fib | 6.691 → 6.672 (-0.3%) | 11.348 → 11.326 (-0.2%) | 8.869 → 8.404 (-5.2%) |
| primes | 58.675 → 58.716 (+0.1%) | 64.707 → 64.658 (-0.1%) | 48.131 → 51.016 (+6.0%) |
| laps | 10.368 → 10.604 (+2.3%) | 32.982 → 32.932 (-0.2%) | 12.992 → 13.944 (+7.3%) |
| utf8 | 20.011 → 19.624 (-1.9%) | 30.862 → 31.818 (+3.1%) | 19.178 → 19.674 (+2.6%) |
| list | 0.865 → 0.896 (+3.6%) | 6.276 → 6.216 (-0.9%) | 2.771 → 2.821 (+1.8%) |
| map | 1.434 → 1.433 (-0.1%) | 6.840 → 6.787 (-0.8%) | 2.678 → 2.704 (+1.0%) |
| strings | 14.053 → 11.655 (-17.1%) | 21.515 → 18.405 (-14.5%) | 12.387 → 10.519 (-15.1%) |
| gc | 23.015 → 23.927 (+4.0%) | 32.709 → 33.239 (+1.6%) | 15.760 → 15.321 (-2.8%) |
| inspect | 0.747 → 0.737 (-1.3%) | 6.124 → 6.048 (-1.2%) | 2.493 → 2.438 (-2.2%) |

[Linux x86-64 builds and sizes](linux/host/summary.md) · [Windows x86-64 builds and sizes](windows/host/summary.md) · [macOS ARM64 builds and sizes](macos/host/summary.md)

## Direct native

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| race | 8.595 → 8.589 (-0.1%) | 13.266 → 13.235 (-0.2%) | 16.495 → 16.647 (+0.9%) |
| fib | 6.366 → 6.365 (0.0%) | 10.937 → 10.972 (+0.3%) | 9.161 → 9.315 (+1.7%) |
| primes | 58.268 → 58.255 (0.0%) | 63.778 → 63.727 (-0.1%) | 48.844 → 50.673 (+3.7%) |
| calls | 4.813 → 4.810 (0.0%) | 9.432 → 9.426 (-0.1%) | 13.468 → 13.202 (-2.0%) |

[Linux x86-64 builds and sizes](linux/native/summary.md) · [Windows x86-64 builds and sizes](windows/native/summary.md) · [macOS ARM64 builds and sizes](macos/native/summary.md)

## Vértice

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| vertice | 64.594 → 69.293 (+7.3%) | 122.879 → 122.427 (-0.4%) | 85.272 → 81.997 (-3.8%) |

[Linux x86-64 builds and sizes](linux/vertice/summary.md) · [Windows x86-64 builds and sizes](windows/vertice/summary.md) · [macOS ARM64 builds and sizes](macos/vertice/summary.md)

## 4,096 list entries

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| inspect | 0.651 → 0.653 (+0.3%) | 7.255 → 7.197 (-0.8%) | 5.789 → 5.782 (-0.1%) |
| list | 0.653 → 0.655 (+0.2%) | 6.955 → 6.911 (-0.6%) | 6.037 → 5.881 (-2.6%) |

[Linux x86-64 builds and sizes](linux/original/summary.md) · [Windows x86-64 builds and sizes](windows/original/summary.md) · [macOS ARM64 builds and sizes](macos/original/summary.md)

## 2,097,152 list entries

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| inspect | 1.337 → 1.324 (-1.0%) | 7.808 → 7.781 (-0.3%) | 6.622 → 7.737 (+16.8%) |
| list | 2.775 → 2.775 (0.0%) | 10.464 → 10.445 (-0.2%) | 13.370 → 13.052 (-2.4%) |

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
| [bc95044](https://github.com/Personed/Krygo/actions/runs/50705574883) | [4](macos/api.json) | +9.9% (2/4) | +9.2% (2/4) | +11.9% (2/4) | 15 → 5 |
| [bc95044](https://github.com/Personed/Krygo/actions/runs/50705574883) | [12](macos/confirmation/api.json) | -1.5% (6/12) | -6.7% (3/12) | -5.7% (5/12) | 15 → 5 |

## HTTP wall time across four rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 56.913 → 56.151 (-1.3%) | 974.094 → 818.881 (-15.9%) | 56.166 → 65.066 (+15.8%) |
| /health · 8 clients | 61.935 → 61.599 (-0.5%) | 149.091 → 117.030 (-21.5%) | 39.938 → 43.874 (+9.9%) |
| /health · 32 clients | 62.085 → 61.698 (-0.6%) | 72.924 → 70.751 (-3.0%) | 36.217 → 39.554 (+9.2%) |
| /health · 128 clients | 65.454 → 65.566 (+0.2%) | 72.947 → 72.587 (-0.5%) | 41.367 → 45.470 (+9.9%) |
| /profile · 1 client | 90.272 → 88.427 (-2.0%) | 851.005 → 887.066 (+4.2%) | 96.169 → 89.213 (-7.2%) |
| /profile · 8 clients | 65.326 → 65.464 (+0.2%) | 324.966 → 331.373 (+2.0%) | 35.216 → 56.827 (+61.4%) |
| /profile · 32 clients | 66.360 → 65.525 (-1.3%) | 143.688 → 142.863 (-0.6%) | 37.515 → 53.233 (+41.9%) |
| /profile · 128 clients | 68.563 → 69.024 (+0.7%) | 117.359 → 116.945 (-0.4%) | 46.081 → 55.852 (+21.2%) |

## HTTP p95 across four rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 0.289 → 0.293 (+1.6%) | 15.917 → 15.841 (-0.5%) | 0.408 → 0.441 (+8.2%) |
| /health · 8 clients | 3.586 → 3.544 (-1.2%) | 20.523 → 16.709 (-18.6%) | 2.735 → 3.276 (+19.8%) |
| /health · 32 clients | 13.741 → 13.932 (+1.4%) | 16.229 → 15.624 (-3.7%) | 8.946 → 10.011 (+11.9%) |
| /health · 128 clients | 44.594 → 45.797 (+2.7%) | 51.016 → 49.016 (-3.9%) | 27.511 → 31.416 (+14.2%) |
| /profile · 1 client | 0.449 → 0.451 (+0.4%) | 16.175 → 16.008 (-1.0%) | 0.885 → 0.706 (-20.2%) |
| /profile · 8 clients | 3.608 → 3.703 (+2.6%) | 25.836 → 26.307 (+1.8%) | 2.451 → 3.989 (+62.7%) |
| /profile · 32 clients | 14.069 → 13.915 (-1.1%) | 26.702 → 26.804 (+0.4%) | 8.191 → 13.616 (+66.2%) |
| /profile · 128 clients | 48.076 → 48.322 (+0.5%) | 72.905 → 69.008 (-5.3%) | 27.616 → 40.487 (+46.6%) |

## HTTP throughput in requests per second

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 3,517 → 3,563 (+1.3%) | 208 → 250 (+20.2%) | 3,561 → 3,291 (-7.6%) |
| /health · 8 clients | 3,229 → 3,247 (+0.5%) | 1,345 → 1,709 (+27.1%) | 5,015 → 4,601 (-8.2%) |
| /health · 32 clients | 3,222 → 3,242 (+0.6%) | 2,743 → 2,827 (+3.1%) | 5,528 → 5,100 (-7.7%) |
| /health · 128 clients | 3,056 → 3,050 (-0.2%) | 2,742 → 2,755 (+0.5%) | 4,904 → 4,399 (-10.3%) |
| /profile · 1 client | 2,216 → 2,263 (+2.1%) | 235 → 226 (-3.9%) | 2,081 → 2,242 (+7.7%) |
| /profile · 8 clients | 3,062 → 3,055 (-0.2%) | 615 → 604 (-1.9%) | 5,689 → 3,521 (-38.1%) |
| /profile · 32 clients | 3,014 → 3,052 (+1.3%) | 1,392 → 1,400 (+0.6%) | 5,388 → 3,757 (-30.3%) |
| /profile · 128 clients | 2,917 → 2,898 (-0.7%) | 1,704 → 1,710 (+0.4%) | 4,369 → 3,584 (-18.0%) |

## HTTP wall time across twelve confirmation rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 55.254 → 55.694 (+0.8%) | 883.275 → 981.040 (+11.1%) | 56.111 → 55.852 (-0.5%) |
| /health · 8 clients | 61.090 → 61.167 (+0.1%) | 141.255 → 164.384 (+16.4%) | 36.640 → 36.090 (-1.5%) |
| /health · 32 clients | 61.615 → 61.566 (-0.1%) | 72.928 → 75.251 (+3.2%) | 37.055 → 34.587 (-6.7%) |
| /profile · 1 client | 84.261 → 87.706 (+4.1%) | 928.898 → 929.416 (+0.1%) | 82.362 → 82.036 (-0.4%) |
| /profile · 8 clients | 65.107 → 64.809 (-0.5%) | 330.595 → 332.105 (+0.5%) | 35.192 → 31.139 (-11.5%) |
| /profile · 32 clients | 65.349 → 65.313 (-0.1%) | 142.566 → 143.336 (+0.5%) | 37.765 → 36.909 (-2.3%) |

## HTTP p95 across twelve confirmation rounds

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| /health · 1 client | 0.295 → 0.292 (-0.9%) | 15.829 → 15.874 (+0.3%) | 0.375 → 0.371 (-0.9%) |
| /health · 8 clients | 3.660 → 3.620 (-1.1%) | 20.246 → 23.133 (+14.3%) | 2.483 → 2.431 (-2.1%) |
| /health · 32 clients | 13.814 → 13.542 (-2.0%) | 16.368 → 16.871 (+3.1%) | 8.723 → 8.228 (-5.7%) |
| /profile · 1 client | 0.441 → 0.443 (+0.6%) | 18.752 → 16.181 (-13.7%) | 0.606 → 0.645 (+6.4%) |
| /profile · 8 clients | 3.648 → 3.591 (-1.6%) | 26.161 → 26.077 (-0.3%) | 2.276 → 1.971 (-13.4%) |
| /profile · 32 clients | 13.436 → 14.076 (+4.8%) | 26.723 → 26.610 (-0.4%) | 8.492 → 7.566 (-10.9%) |

## HTTP startup and allocations

| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| First response | 1.581 → 1.500 (-5.1%) | 24.206 → 26.076 (+7.7%) | 8.110 → 5.341 (-34.1%) |
| /health calls | 15 → 5 (-66.7%) | 15 → 5 (-66.7%) | 15 → 5 (-66.7%) |
| /profile calls | 1,932 → 1,922 (-0.5%) | 1,953 → 1,943 (-0.5%) | 1,932 → 1,922 (-0.5%) |

## Windows loopback checks

Twelve balanced rounds vary the order of the servers. The separate phase measurements use 18 rounds with a byte-identical copy of the baseline as a control.

| Route | Balanced p95 | Balanced wall time |
| --- | ---: | ---: |
| /health x1 | 15.831 → 15.861 (+0.2%) | 896.182 → 972.126 (+8.5%) |
| /health x8 | 21.437 → 21.053 (-1.8%) | 148.247 → 134.719 (-9.1%) |
| /profile x1 | 16.115 → 17.847 (+10.7%) | 857.658 → 911.582 (+6.3%) |
| /profile x8 | 26.296 → 26.133 (-0.6%) | 332.435 → 325.548 (-2.1%) |

| /health clients | 1.1.0 wall | 1.2.0 wall | 1.1.0 copy wall |
| --- | ---: | ---: | ---: |
| 1 | 759.400 | 826.616 | 777.486 |
| 8 | 136.374 | 139.928 | 134.127 |

## Local Linux experiment with one sequential client

The same client requests keep-alive in all three modes. The original server closes each connection. Only the last column of timings uses `serve_keep_alive`. The test checks socket identity on every request. Each p95 in milliseconds is the median of twelve rounds. These results are separate from the CI comparisons. [Local samples](keepalive.json)

| Route | 1.1.0 | 1.2.0 default | 1.2.0 persistent | vs 1.1.0 | vs 1.2.0 default |
| --- | ---: | ---: | ---: | ---: | ---: |
| /health | 0.089 | 0.094 | 0.061 | -30.9% | -34.9% |
| /profile | 0.166 | 0.179 | 0.137 | -17.3% | -23.3% |

## Effect of the last compiler changes

Each percentage is relative to 1.1.0 in its own job. The [previous run](previous/) used `53149b8` with tracing linked into every C11 executable. The current build links it on demand, batches incremental checks and preserves UTF-8 lengths through joins and trims. Different runners can contribute to the differences.

| Platform | Previous C11 build | Final C11 build | Previous edit | Final edit |
| --- | ---: | ---: | ---: | ---: |
| Linux x86-64 | +64.7% | +2.1% | +0.3% | +1.5% |
| Windows x86-64 | +301.0% | +1.2% | -0.9% | -1.1% |
| macOS ARM64 | +29.9% | +4.1% | +22.8% | -1.3% |

## Slowdown signals

14 series meet both criteria. The median increased at least 10% and at least 75% of the pairs were slower. This screen covers build, process, HTTP wall and p95 times. Related signals can reflect the same underlying workload. Small samples need confirmation.

| Platform | Suite | Workload | Metric | Change | Pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| linux | repeat | utf8 | process | +12.8% | 40 |
| windows | balanced | /profile x1 | p95 | +10.7% | 12 |
| macos | rebuild | compiler | build | +12.7% | 4 |
| macos | rust | fib | build | +18.7% | 6 |
| macos | host | utf8 | build | +18.7% | 6 |
| macos | host | gc | build | +23.4% | 6 |
| macos | api | /health x8 | p95 | +19.8% | 4 |
| macos | api | /health x128 | p95 | +14.2% | 4 |
| macos | api | /profile x8 | wall | +61.4% | 4 |
| macos | api | /profile x8 | p95 | +62.7% | 4 |
| macos | api | /profile x32 | wall | +41.9% | 4 |
| macos | api | /profile x32 | p95 | +66.2% | 4 |
| macos | api | /profile x128 | wall | +21.2% | 4 |
| macos | api | /profile x128 | p95 | +46.6% | 4 |

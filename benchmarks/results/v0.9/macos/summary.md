# C11 backend comparison

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T21:03:42+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 111.19 → 112.59 | +1.3% | 33704 → 33704 | +0.0% | 21.501 → 23.197 | 0.93× | 2.194 → 2.753 |
| fib | 87.60 → 86.29 | -1.5% | 33704 → 33704 | +0.0% | 9.821 → 10.204 | 0.96× | 2.349 → 2.449 |
| primes | 106.82 → 94.13 | -11.9% | 33704 → 33704 | +0.0% | 41.899 → 42.568 | 0.98× | 3.382 → 4.624 |
| laps | 129.01 → 130.85 | +1.4% | 50872 → 50872 | +0.0% | 14.129 → 14.215 | 0.99× | 0.357 → 0.302 |
| utf8 | 196.35 → 190.96 | -2.7% | 67144 → 67144 | +0.0% | 23.549 → 23.671 | 0.99× | 0.817 → 1.235 |
| list | 142.61 → 133.17 | -6.6% | 50488 → 50488 | +0.0% | 2.495 → 2.282 | 1.09× | 0.273 → 0.100 |
| map | 127.37 → 126.70 | -0.5% | 50568 → 50568 | +0.0% | 3.046 → 3.025 | 1.01× | 0.135 → 0.125 |
| strings | 164.37 → 157.78 | -4.0% | 50600 → 50600 | +0.0% | 12.426 → 12.404 | 1.00× | 0.357 → 0.221 |
| gc | 142.41 → 138.83 | -2.5% | 50488 → 50488 | +0.0% | 14.616 → 14.881 | 0.98× | 0.748 → 0.901 |
| inspect | 109.09 → 115.72 | +6.1% | 50488 → 50488 | +0.0% | 5.224 → 4.322 | 1.21× | 1.258 → 0.999 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T00:39:56+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 83.58 → 87.95 | +5.2% | 33704 → 33704 | +0.0% | 15.716 → 15.982 | 0.98× | 0.525 → 0.704 |
| fib | 85.00 → 81.07 | -4.6% | 33704 → 33704 | +0.0% | 8.290 → 8.488 | 0.98× | 0.345 → 0.390 |
| primes | 89.03 → 89.86 | +0.9% | 33704 → 33704 | +0.0% | 37.850 → 38.863 | 0.97× | 1.481 → 1.703 |
| laps | 156.34 → 148.37 | -5.1% | 50776 → 50776 | +0.0% | 15.386 → 15.147 | 1.02× | 0.455 → 0.415 |
| utf8 | 213.34 → 209.09 | -2.0% | 67144 → 67144 | +0.0% | 22.796 → 23.016 | 0.99× | 1.998 → 1.786 |
| list | 113.44 → 116.91 | +3.1% | 50488 → 50488 | +0.0% | 3.144 → 3.268 | 0.96× | 0.446 → 0.447 |
| map | 127.41 → 131.20 | +3.0% | 50568 → 50568 | +0.0% | 3.344 → 3.318 | 1.01× | 0.299 → 0.175 |
| strings | 184.67 → 192.43 | +4.2% | 50600 → 50600 | +0.0% | 14.933 → 12.814 | 1.17× | 0.384 → 0.175 |
| gc | 163.64 → 150.56 | -8.0% | 50488 → 50488 | +0.0% | 16.269 → 14.878 | 1.09× | 1.474 → 0.901 |
| inspect | 108.40 → 108.30 | -0.1% | 50488 → 50488 | +0.0% | 2.911 → 2.750 | 1.06× | 0.329 → 0.187 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

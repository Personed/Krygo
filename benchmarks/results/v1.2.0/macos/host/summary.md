# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T03:12:04+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 89.87 → 103.02 | +14.6% | 33704 → 33704 | +0.0% | 20.790 → 20.288 | 1.02× | 4.106 → 4.479 |
| fib | 109.86 → 108.87 | -0.9% | 33704 → 33704 | +0.0% | 9.528 → 9.829 | 0.97× | 0.237 → 0.559 |
| primes | 86.38 → 87.45 | +1.2% | 33704 → 33704 | +0.0% | 41.057 → 39.839 | 1.03× | 4.183 → 1.724 |
| laps | 145.55 → 160.42 | +10.2% | 50776 → 50776 | +0.0% | 14.630 → 14.439 | 1.01× | 0.863 → 0.855 |
| utf8 | 176.21 → 190.71 | +8.2% | 67144 → 67144 | +0.0% | 24.896 → 24.656 | 1.01× | 1.364 → 1.692 |
| list | 114.80 → 112.78 | -1.8% | 50488 → 50488 | +0.0% | 2.413 → 2.402 | 1.00× | 0.113 → 0.099 |
| map | 171.94 → 203.65 | +18.4% | 50568 → 50568 | +0.0% | 4.650 → 5.169 | 0.90× | 0.860 → 1.562 |
| strings | 255.44 → 272.51 | +6.7% | 50600 → 50600 | +0.0% | 22.009 → 18.432 | 1.19× | 2.763 → 3.386 |
| gc | 280.15 → 282.68 | +0.9% | 50488 → 50488 | +0.0% | 30.175 → 30.730 | 0.98× | 5.346 → 6.046 |
| inspect | 200.82 → 225.89 | +12.5% | 50488 → 50488 | +0.0% | 6.406 → 6.002 | 1.07× | 0.683 → 0.893 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

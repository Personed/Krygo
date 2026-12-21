# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T00:39:56+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 3.96 → 4.01 | +1.3% | 33298 → 33298 | +0.0% | 17.869 → 18.073 | 0.99× | 0.957 → 1.662 |
| fib | 4.71 → 5.04 | +7.0% | 33298 → 33298 | +0.0% | 11.534 → 10.978 | 1.05× | 1.419 → 1.454 |
| primes | 4.62 → 4.38 | -5.2% | 33298 → 33298 | +0.0% | 48.503 → 48.410 | 1.00× | 4.240 → 3.170 |
| calls | 4.58 → 4.39 | -4.2% | 33298 → 33298 | +0.0% | 10.347 → 11.885 | 0.87× | 1.372 → 2.965 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

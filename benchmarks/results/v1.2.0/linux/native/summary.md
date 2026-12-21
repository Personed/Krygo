# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T00:39:00+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 0.96 → 0.98 | +1.9% | 726 → 726 | +0.0% | 8.585 → 8.588 | 1.00× | 0.007 → 0.020 |
| fib | 0.96 → 0.97 | +1.6% | 553 → 553 | +0.0% | 6.364 → 6.365 | 1.00× | 0.016 → 0.011 |
| primes | 0.97 → 1.00 | +2.4% | 673 → 673 | +0.0% | 58.208 → 58.203 | 1.00× | 0.044 → 0.044 |
| calls | 0.94 → 0.97 | +3.3% | 625 → 625 | +0.0% | 4.789 → 4.792 | 1.00× | 0.006 → 0.012 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

# Native executable comparison

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `f927e329963c0e883a61a2e38f25339d46456ee7`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T21:38:00+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.07 → 1.07 | -0.5% | 726 → 726 | +0.0% | 8.585 → 8.588 | 1.00× | 0.016 → 0.012 |
| fib | 1.05 → 1.02 | -2.8% | 553 → 553 | +0.0% | 6.377 → 6.378 | 1.00× | 0.010 → 0.008 |
| primes | 1.08 → 1.07 | -1.2% | 657 → 657 | +0.0% | 66.840 → 66.853 | 1.00× | 0.030 → 0.025 |
| calls | 1.07 → 1.06 | -1.0% | 625 → 625 | +0.0% | 4.787 → 4.787 | 1.00× | 0.006 → 0.008 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

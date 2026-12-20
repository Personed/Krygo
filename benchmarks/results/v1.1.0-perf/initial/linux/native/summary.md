# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:53:16+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.17 → 1.19 | +2.0% | 726 → 726 | +0.0% | 11.066 → 11.065 | 1.00× | 0.014 → 0.012 |
| fib | 1.17 → 1.17 | -0.1% | 553 → 553 | +0.0% | 8.180 → 8.190 | 1.00× | 0.006 → 0.007 |
| primes | 1.20 → 1.21 | +0.5% | 673 → 673 | +0.0% | 75.043 → 75.029 | 1.00× | 0.030 → 0.033 |
| calls | 1.17 → 1.20 | +2.4% | 625 → 625 | +0.0% | 6.162 → 6.159 | 1.00× | 0.011 → 0.007 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

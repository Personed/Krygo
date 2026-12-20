# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T22:02:44+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 0.94 → 0.96 | +3.0% | 726 → 726 | +0.0% | 8.590 → 8.591 | 1.00× | 0.013 → 0.015 |
| fib | 0.92 → 0.93 | +0.6% | 553 → 553 | +0.0% | 6.376 → 6.379 | 1.00× | 0.012 → 0.011 |
| primes | 0.97 → 0.98 | +1.6% | 673 → 673 | +0.0% | 58.241 → 58.257 | 1.00× | 0.016 → 0.026 |
| calls | 0.93 → 0.97 | +4.2% | 625 → 625 | +0.0% | 4.804 → 4.803 | 1.00× | 0.012 → 0.007 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

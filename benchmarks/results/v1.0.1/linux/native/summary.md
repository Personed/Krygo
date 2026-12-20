# Native executable comparison

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T16:33:53+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.14 → 1.15 | +0.7% | 726 → 726 | +0.0% | 9.841 → 9.850 | 1.00× | 0.015 → 0.016 |
| fib | 1.09 → 1.10 | +0.5% | 553 → 553 | +0.0% | 7.371 → 7.369 | 1.00× | 0.023 → 0.020 |
| primes | 1.11 → 1.09 | -2.4% | 673 → 673 | +0.0% | 66.405 → 66.374 | 1.00× | 0.066 → 0.043 |
| calls | 1.10 → 1.10 | +0.2% | 625 → 625 | +0.0% | 5.474 → 5.468 | 1.00× | 0.015 → 0.010 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

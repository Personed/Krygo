# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T22:09:57+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.09 → 1.13 | +3.4% | 726 → 726 | +0.0% | 9.794 → 9.804 | 1.00× | 0.053 → 0.040 |
| fib | 1.08 → 1.09 | +1.7% | 553 → 553 | +0.0% | 7.363 → 7.364 | 1.00× | 0.029 → 0.029 |
| primes | 1.11 → 1.16 | +3.8% | 673 → 673 | +0.0% | 66.407 → 66.470 | 1.00× | 0.050 → 0.073 |
| calls | 1.08 → 1.13 | +4.9% | 625 → 625 | +0.0% | 5.476 → 5.475 | 1.00× | 0.034 → 0.027 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

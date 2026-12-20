# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:01:05+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.10 → 1.11 | +0.8% | 726 → 726 | +0.0% | 9.876 → 9.862 | 1.00× | 0.034 → 0.030 |
| fib | 1.10 → 1.13 | +2.3% | 553 → 553 | +0.0% | 7.420 → 7.394 | 1.00× | 0.031 → 0.030 |
| primes | 1.11 → 1.14 | +2.0% | 673 → 673 | +0.0% | 66.495 → 66.547 | 1.00× | 0.079 → 0.067 |
| calls | 1.13 → 1.16 | +2.6% | 625 → 625 | +0.0% | 5.546 → 5.554 | 1.00× | 0.052 → 0.030 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

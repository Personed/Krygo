# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

INTEL(R) XEON(R) PLATINUM 8573C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:56:43+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 0.88 → 0.89 | +1.3% | 726 → 726 | +0.0% | 17.294 → 17.331 | 1.00× | 0.066 → 0.047 |
| fib | 0.87 → 0.89 | +2.8% | 553 → 553 | +0.0% | 7.491 → 7.491 | 1.00× | 0.027 → 0.032 |
| primes | 0.90 → 0.94 | +4.5% | 673 → 673 | +0.0% | 73.077 → 73.117 | 1.00× | 0.247 → 0.082 |
| calls | 0.86 → 0.91 | +6.7% | 625 → 625 | +0.0% | 5.385 → 5.411 | 1.00× | 0.038 → 0.032 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

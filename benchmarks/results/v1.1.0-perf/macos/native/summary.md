# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:10:41+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 4.12 → 4.21 | +2.0% | 33298 → 33298 | +0.0% | 15.998 → 15.932 | 1.00× | 0.601 → 0.310 |
| fib | 5.25 → 4.98 | -5.1% | 33298 → 33298 | +0.0% | 8.785 → 8.762 | 1.00× | 0.347 → 0.361 |
| primes | 6.43 → 5.30 | -17.5% | 33298 → 33298 | +0.0% | 41.532 → 42.489 | 0.98× | 1.672 → 2.102 |
| calls | 20.12 → 14.04 | -30.2% | 33298 → 33298 | +0.0% | 9.961 → 10.358 | 0.96× | 0.898 → 1.154 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

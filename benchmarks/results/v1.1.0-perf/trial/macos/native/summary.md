# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:04:32+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 3.57 → 3.71 | +4.1% | 33298 → 33298 | +0.0% | 14.034 → 15.104 | 0.93× | 0.970 → 1.041 |
| fib | 3.44 → 3.42 | -0.6% | 33298 → 33298 | +0.0% | 7.659 → 7.609 | 1.01× | 0.700 → 0.805 |
| primes | 3.81 → 3.92 | +2.9% | 33298 → 33298 | +0.0% | 39.975 → 39.418 | 1.01× | 1.482 → 1.852 |
| calls | 3.55 → 3.59 | +1.1% | 33298 → 33298 | +0.0% | 7.994 → 8.112 | 0.99× | 0.408 → 0.482 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

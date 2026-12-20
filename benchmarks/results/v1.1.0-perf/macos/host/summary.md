# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:10:41+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 98.69 → 95.85 | -2.9% | 33704 → 33704 | +0.0% | 18.059 → 17.861 | 1.01× | 0.914 → 0.656 |
| fib | 91.40 → 89.73 | -1.8% | 33704 → 33704 | +0.0% | 10.496 → 9.905 | 1.06× | 0.918 → 0.917 |
| primes | 103.57 → 100.24 | -3.2% | 33704 → 33704 | +0.0% | 56.529 → 50.910 | 1.11× | 9.281 → 4.990 |
| laps | 243.06 → 265.21 | +9.1% | 50776 → 50776 | +0.0% | 20.661 → 21.862 | 0.95× | 3.500 → 4.328 |
| utf8 | 342.42 → 342.73 | +0.1% | 67144 → 67144 | +0.0% | 32.515 → 30.360 | 1.07× | 3.435 → 2.486 |
| list | 166.24 → 160.90 | -3.2% | 50488 → 50488 | +0.0% | 4.433 → 6.100 | 0.73× | 1.266 → 1.700 |
| map | 166.45 → 157.21 | -5.6% | 50568 → 50568 | +0.0% | 4.907 → 4.838 | 1.01× | 0.365 → 0.542 |
| strings | 239.33 → 258.11 | +7.8% | 50600 → 50600 | +0.0% | 20.223 → 21.802 | 0.93× | 2.123 → 2.268 |
| gc | 165.65 → 165.91 | +0.2% | 50488 → 50488 | +0.0% | 16.965 → 16.530 | 1.03× | 1.636 → 0.816 |
| inspect | 150.10 → 131.91 | -12.1% | 50488 → 50488 | +0.0% | 3.476 → 3.449 | 1.01× | 0.201 → 0.226 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

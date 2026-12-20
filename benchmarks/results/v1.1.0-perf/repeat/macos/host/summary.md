# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:58:17+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 116.16 → 108.19 | -6.9% | 33704 → 33704 | +0.0% | 20.584 → 20.738 | 0.99× | 1.933 → 2.274 |
| fib | 95.58 → 96.17 | +0.6% | 33704 → 33704 | +0.0% | 13.674 → 12.674 | 1.08× | 1.912 → 2.284 |
| primes | 99.97 → 102.70 | +2.7% | 33704 → 33704 | +0.0% | 68.331 → 58.749 | 1.16× | 9.582 → 9.670 |
| laps | 231.40 → 226.28 | -2.2% | 50776 → 50776 | +0.0% | 24.702 → 22.238 | 1.11× | 5.603 → 0.917 |
| utf8 | 364.74 → 337.82 | -7.4% | 67144 → 67144 | +0.0% | 32.267 → 33.794 | 0.95× | 2.361 → 5.386 |
| list | 173.19 → 187.14 | +8.1% | 50488 → 50488 | +0.0% | 5.436 → 4.316 | 1.26× | 1.279 → 0.904 |
| map | 153.75 → 189.34 | +23.1% | 50568 → 50568 | +0.0% | 4.313 → 4.449 | 0.97× | 0.573 → 0.801 |
| strings | 222.05 → 238.28 | +7.3% | 50600 → 50600 | +0.0% | 20.641 → 20.791 | 0.99× | 1.468 → 1.325 |
| gc | 168.63 → 170.36 | +1.0% | 50488 → 50488 | +0.0% | 19.147 → 20.684 | 0.93× | 2.895 → 3.517 |
| inspect | 122.24 → 120.42 | -1.5% | 50488 → 50488 | +0.0% | 4.297 → 4.679 | 0.92× | 1.265 → 1.455 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

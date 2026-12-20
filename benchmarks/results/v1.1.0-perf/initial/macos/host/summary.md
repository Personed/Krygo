# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:54:21+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 98.00 → 116.24 | +18.6% | 33704 → 33704 | +0.0% | 20.194 → 19.946 | 1.01× | 2.279 → 1.545 |
| fib | 103.48 → 106.74 | +3.1% | 33704 → 33704 | +0.0% | 11.922 → 12.408 | 0.96× | 2.155 → 2.295 |
| primes | 141.00 → 154.68 | +9.7% | 33704 → 33704 | +0.0% | 47.526 → 45.777 | 1.04× | 2.569 → 2.522 |
| laps | 153.90 → 160.83 | +4.5% | 50776 → 50776 | +0.0% | 18.327 → 18.220 | 1.01× | 1.104 → 1.090 |
| utf8 | 239.52 → 223.12 | -6.8% | 67144 → 67144 | +0.0% | 25.172 → 25.548 | 0.99× | 1.944 → 2.126 |
| list | 193.38 → 196.50 | +1.6% | 50488 → 50488 | +0.0% | 6.984 → 6.985 | 1.00× | 1.152 → 1.585 |
| map | 357.96 → 322.78 | -9.8% | 50568 → 50568 | +0.0% | 6.771 → 6.275 | 1.08× | 1.374 → 1.674 |
| strings | 264.84 → 303.92 | +14.8% | 50600 → 50600 | +0.0% | 22.494 → 20.867 | 1.08× | 4.033 → 2.884 |
| gc | 143.19 → 136.96 | -4.4% | 50488 → 50488 | +0.0% | 22.877 → 22.156 | 1.03× | 4.748 → 4.494 |
| inspect | 132.54 → 145.27 | +9.6% | 50488 → 50488 | +0.0% | 2.834 → 2.829 | 1.00× | 0.224 → 0.324 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

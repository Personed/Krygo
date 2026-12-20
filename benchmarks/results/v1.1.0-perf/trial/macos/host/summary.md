# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:04:32+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 83.19 → 77.22 | -7.2% | 33704 → 33704 | +0.0% | 14.292 → 14.711 | 0.97× | 0.438 → 1.018 |
| fib | 67.92 → 67.93 | +0.0% | 33704 → 33704 | +0.0% | 7.350 → 7.136 | 1.03× | 0.249 → 0.196 |
| primes | 74.82 → 74.79 | -0.0% | 33704 → 33704 | +0.0% | 38.002 → 38.465 | 0.99× | 2.861 → 3.265 |
| laps | 155.86 → 160.07 | +2.7% | 50776 → 50776 | +0.0% | 14.467 → 13.134 | 1.10× | 1.492 → 0.506 |
| utf8 | 185.29 → 181.47 | -2.1% | 67144 → 67144 | +0.0% | 19.068 → 19.352 | 0.99× | 0.876 → 1.051 |
| list | 99.46 → 101.54 | +2.1% | 50488 → 50488 | +0.0% | 2.158 → 2.042 | 1.06× | 0.194 → 0.071 |
| map | 117.23 → 113.52 | -3.2% | 50568 → 50568 | +0.0% | 3.548 → 3.521 | 1.01× | 0.307 → 0.244 |
| strings | 164.55 → 174.59 | +6.1% | 50600 → 50600 | +0.0% | 12.573 → 13.031 | 0.96× | 0.246 → 0.550 |
| gc | 109.53 → 122.61 | +11.9% | 50488 → 50488 | +0.0% | 15.581 → 14.914 | 1.04× | 1.227 → 1.027 |
| inspect | 98.05 → 107.48 | +9.6% | 50488 → 50488 | +0.0% | 2.472 → 2.440 | 1.01× | 0.350 → 0.273 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

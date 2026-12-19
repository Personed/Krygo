# C11 backend comparison

Baseline `4ce61402621b2ede693afd14e3d234fe58dee455`

Candidate `0e0ede322733f19c3a9431a93b928c5a22b7782f`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T18:58:44+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 119.46 → 113.07 | -5.3% | 33736 → 33736 | +0.0% | 15.543 → 15.637 | 0.99× | 0.517 → 0.330 |
| fib | 92.30 → 92.70 | +0.4% | 33736 → 33736 | +0.0% | 8.501 → 8.368 | 1.02× | 0.503 → 0.414 |
| primes | 112.11 → 105.96 | -5.5% | 33736 → 33736 | +0.0% | 45.556 → 44.073 | 1.03× | 7.235 → 2.931 |
| laps | 175.65 → 198.56 | +13.0% | 50856 → 50856 | +0.0% | 24.542 → 23.624 | 1.04× | 1.777 → 1.376 |
| utf8 | 179.86 → 189.44 | +5.3% | 67144 → 67144 | +0.0% | 44.306 → 46.111 | 0.96× | 3.350 → 5.034 |
| list | 149.32 → 138.02 | -7.6% | 50488 → 50488 | +0.0% | 19.679 → 2.935 | 6.71× | 0.939 → 0.277 |
| map | 178.38 → 209.91 | +17.7% | 50584 → 50616 | +0.1% | 22.045 → 4.670 | 4.72× | 1.108 → 0.524 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

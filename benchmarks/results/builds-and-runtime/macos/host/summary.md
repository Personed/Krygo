# C11 backend comparison

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T22:11:53+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 101.25 → 111.35 | +10.0% | 33704 → 33704 | +0.0% | 15.603 → 15.100 | 1.03× | 1.122 → 1.286 |
| fib | 88.57 → 89.21 | +0.7% | 33704 → 33704 | +0.0% | 9.216 → 8.855 | 1.04× | 0.808 → 0.648 |
| primes | 87.55 → 84.07 | -4.0% | 33704 → 33704 | +0.0% | 37.831 → 37.850 | 1.00× | 0.535 → 1.009 |
| laps | 132.35 → 137.97 | +4.3% | 50872 → 50776 | -0.2% | 15.684 → 13.752 | 1.14× | 0.751 → 0.559 |
| utf8 | 175.58 → 191.04 | +8.8% | 67144 → 67144 | +0.0% | 20.565 → 20.026 | 1.03× | 0.592 → 0.688 |
| list | 125.04 → 122.16 | -2.3% | 50488 → 50488 | +0.0% | 1.968 → 1.970 | 1.00× | 0.043 → 0.071 |
| map | 130.70 → 130.70 | +0.0% | 50568 → 50568 | +0.0% | 4.417 → 4.479 | 0.99× | 0.521 → 0.695 |
| strings | 195.54 → 188.96 | -3.4% | 50600 → 50600 | +0.0% | 13.341 → 13.371 | 1.00× | 1.134 → 0.985 |
| gc | 139.83 → 134.23 | -4.0% | 50488 → 50488 | +0.0% | 15.204 → 15.009 | 1.01× | 0.413 → 0.365 |
| inspect | 116.07 → 104.02 | -10.4% | 50488 → 50488 | +0.0% | 1.913 → 1.928 | 0.99× | 0.031 → 0.033 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

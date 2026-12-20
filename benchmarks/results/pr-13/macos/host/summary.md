# C11 backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T17:38:14+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 103.42 → 112.14 | +8.4% | 33704 → 33704 | +0.0% | 19.028 → 19.232 | 0.99× | 2.008 → 2.020 |
| fib | 104.41 → 97.46 | -6.7% | 33704 → 33704 | +0.0% | 9.846 → 9.599 | 1.03× | 0.919 → 0.870 |
| primes | 99.59 → 101.39 | +1.8% | 33704 → 33704 | +0.0% | 50.035 → 45.385 | 1.10× | 9.772 → 4.384 |
| laps | 172.21 → 184.00 | +6.8% | 50776 → 50776 | +0.0% | 20.760 → 19.980 | 1.04× | 3.707 → 3.309 |
| utf8 | 211.02 → 205.60 | -2.6% | 67144 → 67144 | +0.0% | 24.483 → 23.399 | 1.05× | 1.807 → 0.825 |
| list | 137.08 → 132.02 | -3.7% | 50488 → 50488 | +0.0% | 4.559 → 4.777 | 0.95× | 0.517 → 0.727 |
| map | 159.07 → 147.53 | -7.3% | 50568 → 50568 | +0.0% | 5.279 → 5.706 | 0.93× | 0.630 → 1.182 |
| strings | 180.87 → 193.49 | +7.0% | 50600 → 50600 | +0.0% | 17.025 → 17.143 | 0.99× | 1.666 → 1.091 |
| gc | 148.07 → 152.75 | +3.2% | 50488 → 50488 | +0.0% | 16.580 → 17.512 | 0.95× | 1.315 → 1.387 |
| inspect | 113.50 → 111.37 | -1.9% | 50488 → 50488 | +0.0% | 4.299 → 4.486 | 0.96× | 0.732 → 0.822 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

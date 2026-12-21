# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T01:13:45+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 93.38 → 91.62 | -1.9% | 33704 → 33704 | +0.0% | 16.770 → 16.973 | 0.99× | 0.471 → 0.462 |
| fib | 72.80 → 71.53 | -1.7% | 33704 → 33704 | +0.0% | 8.869 → 8.404 | 1.06× | 0.889 → 0.901 |
| primes | 71.32 → 74.80 | +4.9% | 33704 → 33704 | +0.0% | 48.131 → 51.016 | 0.94× | 6.942 → 9.180 |
| laps | 169.51 → 167.62 | -1.1% | 50776 → 50776 | +0.0% | 12.992 → 13.944 | 0.93× | 0.861 → 1.663 |
| utf8 | 180.19 → 213.93 | +18.7% | 67144 → 67144 | +0.0% | 19.178 → 19.674 | 0.97× | 0.841 → 0.709 |
| list | 106.11 → 109.70 | +3.4% | 50488 → 50488 | +0.0% | 2.771 → 2.821 | 0.98× | 0.102 → 0.102 |
| map | 129.93 → 123.42 | -5.0% | 50568 → 50568 | +0.0% | 2.678 → 2.704 | 0.99× | 0.145 → 0.098 |
| strings | 169.75 → 156.92 | -7.6% | 50600 → 50600 | +0.0% | 12.387 → 10.519 | 1.18× | 0.198 → 0.294 |
| gc | 116.50 → 143.77 | +23.4% | 50488 → 50488 | +0.0% | 15.760 → 15.321 | 1.03× | 1.667 → 0.950 |
| inspect | 105.24 → 118.67 | +12.8% | 50488 → 50488 | +0.0% | 2.493 → 2.438 | 1.02× | 0.485 → 0.507 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

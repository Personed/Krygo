# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:01:54+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 96.91 → 104.72 | +8.1% | 33704 → 33704 | +0.0% | 19.288 → 18.873 | 1.02× | 1.000 → 1.214 |
| fib | 97.89 → 98.54 | +0.7% | 33704 → 33704 | +0.0% | 11.090 → 10.711 | 1.04× | 0.366 → 0.684 |
| primes | 115.17 → 109.19 | -5.2% | 33704 → 33704 | +0.0% | 42.399 → 43.692 | 0.97× | 3.839 → 5.041 |
| laps | 180.14 → 176.09 | -2.2% | 50776 → 50776 | +0.0% | 14.820 → 14.371 | 1.03× | 0.761 → 0.376 |
| utf8 | 251.52 → 230.64 | -8.3% | 67144 → 67144 | +0.0% | 23.431 → 23.478 | 1.00× | 0.813 → 0.728 |
| list | 129.53 → 117.49 | -9.3% | 50488 → 50488 | +0.0% | 2.990 → 2.949 | 1.01× | 0.099 → 0.088 |
| map | 138.61 → 131.07 | -5.4% | 50568 → 50568 | +0.0% | 3.849 → 4.251 | 0.91× | 0.274 → 0.530 |
| strings | 236.04 → 251.88 | +6.7% | 50600 → 50600 | +0.0% | 15.012 → 15.359 | 0.98× | 1.036 → 1.297 |
| gc | 130.23 → 132.00 | +1.4% | 50488 → 50488 | +0.0% | 14.127 → 14.297 | 0.99× | 0.497 → 0.373 |
| inspect | 105.45 → 105.20 | -0.2% | 50488 → 50488 | +0.0% | 2.983 → 3.030 | 0.98× | 0.167 → 0.124 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

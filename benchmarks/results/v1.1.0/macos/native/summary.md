# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:01:54+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 4.28 → 4.32 | +1.1% | 33298 → 33298 | +0.0% | 14.676 → 14.399 | 1.02× | 0.205 → 0.393 |
| fib | 4.41 → 4.59 | +4.3% | 33298 → 33298 | +0.0% | 8.009 → 8.525 | 0.94× | 0.521 → 0.765 |
| primes | 4.38 → 4.39 | +0.3% | 33298 → 33298 | +0.0% | 38.879 → 39.004 | 1.00× | 1.567 → 1.131 |
| calls | 3.80 → 3.90 | +2.6% | 33298 → 33298 | +0.0% | 8.320 → 8.280 | 1.00× | 0.321 → 0.477 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

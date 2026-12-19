# Native executable comparison

Baseline `2431e67637dbda441871bdc6407976b414a823af`

Candidate `72f3e04bcc88b18b88f43674223510601f3945ef`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T20:27:56+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 4.71 → 4.54 | -3.5% | 33298 → 33298 | +0.0% | 23.306 → 18.859 | 1.24× | 1.759 → 2.240 |
| fib | 4.89 → 4.25 | -12.9% | 33298 → 33298 | +0.0% | 13.330 → 8.347 | 1.60× | 0.475 → 0.267 |
| primes | 4.68 → 4.44 | -5.0% | 33298 → 33298 | +0.0% | 75.663 → 46.405 | 1.63× | 4.543 → 3.015 |
| calls | 4.62 → 4.48 | -3.0% | 33298 → 33298 | +0.0% | 9.731 → 7.903 | 1.23× | 0.333 → 0.493 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

# C11 backend comparison

Baseline `7211ac38744e9ca78104b54a83d6c1787030acfa`

Candidate `e61e9c669a50d9d9d1543ef153bd9f42d36b63e2`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T19:23:16+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 77.32 → 73.11 | -5.4% | 33736 → 33704 | -0.1% | 16.805 → 16.646 | 1.01× | 0.991 → 0.701 |
| fib | 89.76 → 92.80 | +3.4% | 33736 → 33704 | -0.1% | 9.674 → 9.428 | 1.03× | 0.827 → 0.668 |
| primes | 81.14 → 84.01 | +3.5% | 33736 → 33704 | -0.1% | 39.750 → 40.242 | 0.99× | 2.625 → 2.256 |
| laps | 148.05 → 138.05 | -6.8% | 50856 → 50872 | +0.0% | 25.778 → 18.001 | 1.43× | 0.814 → 1.547 |
| utf8 | 206.41 → 189.90 | -8.0% | 67144 → 67144 | +0.0% | 44.997 → 23.069 | 1.95× | 4.686 → 1.913 |
| list | 148.27 → 129.73 | -12.5% | 50488 → 50488 | +0.0% | 3.356 → 3.284 | 1.02× | 0.098 → 0.127 |
| map | 157.60 → 138.78 | -11.9% | 50616 → 50568 | -0.1% | 3.405 → 3.478 | 0.98× | 0.382 → 0.437 |
| strings | 153.60 → 187.68 | +22.2% | 50600 → 50600 | +0.0% | 71.884 → 15.536 | 4.63× | 2.895 → 1.811 |
| gc | 156.80 → 158.33 | +1.0% | 50488 → 50488 | +0.0% | 20.123 → 14.130 | 1.42× | 2.045 → 1.979 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

# C11 backend comparison

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `f927e329963c0e883a61a2e38f25339d46456ee7`

Intel64 Family 6 Model 207 Stepping 2, GenuineIntel · Windows 2025Server · 4 available CPU(s) · 2026-12-19T21:39:56+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 143.66 → 142.07 | -1.1% | 39936 → 39936 | +0.0% | 23.159 → 23.158 | 1.00× | 0.119 → 0.167 |
| fib | 134.25 → 132.81 | -1.1% | 39936 → 39936 | +0.0% | 15.526 → 15.459 | 1.00× | 0.166 → 0.134 |
| primes | 141.25 → 144.86 | +2.6% | 39936 → 39936 | +0.0% | 81.665 → 81.245 | 1.01× | 0.622 → 0.269 |
| laps | 288.00 → 289.00 | +0.3% | 45568 → 45568 | +0.0% | 57.911 → 57.807 | 1.00× | 0.604 → 0.367 |
| utf8 | 380.79 → 377.19 | -0.9% | 61440 → 61440 | +0.0% | 39.372 → 39.581 | 0.99× | 0.300 → 0.337 |
| list | 234.42 → 233.05 | -0.6% | 44032 → 44032 | +0.0% | 8.405 → 8.371 | 1.00× | 0.191 → 0.091 |
| map | 275.17 → 275.45 | +0.1% | 45568 → 45568 | +0.0% | 10.872 → 10.823 | 1.00× | 0.140 → 0.096 |
| strings | 314.32 → 313.52 | -0.3% | 48128 → 48128 | +0.0% | 24.570 → 24.401 | 1.01× | 0.174 → 0.202 |
| gc | 250.13 → 248.13 | -0.8% | 45568 → 45568 | +0.0% | 36.155 → 36.603 | 0.99× | 0.485 → 0.564 |
| inspect | 197.27 → 198.89 | +0.8% | 43008 → 43008 | +0.0% | 7.697 → 7.689 | 1.00× | 0.176 → 0.248 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

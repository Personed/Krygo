# Native executable comparison

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `f927e329963c0e883a61a2e38f25339d46456ee7`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T21:39:25+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 8.04 → 4.52 | -43.8% | 33298 → 33298 | +0.0% | 17.649 → 18.070 | 0.98× | 2.222 → 2.022 |
| fib | 4.58 → 4.03 | -12.0% | 33298 → 33298 | +0.0% | 10.553 → 9.719 | 1.09× | 2.033 → 1.140 |
| primes | 5.09 → 4.59 | -9.8% | 33298 → 33298 | +0.0% | 53.927 → 54.020 | 1.00× | 8.989 → 8.620 |
| calls | 5.70 → 5.94 | +4.1% | 33298 → 33298 | +0.0% | 10.810 → 10.757 | 1.00× | 1.509 → 1.716 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

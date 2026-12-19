# Native executable comparison

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `f927e329963c0e883a61a2e38f25339d46456ee7`

Intel64 Family 6 Model 207 Stepping 2, GenuineIntel · Windows 2025Server · 4 available CPU(s) · 2026-12-19T21:39:56+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 7.16 → 7.06 | -1.4% | 2560 → 2560 | +0.0% | 21.036 → 21.007 | 1.00× | 0.400 → 0.299 |
| fib | 7.12 → 7.38 | +3.7% | 2048 → 2048 | +0.0% | 12.609 → 12.322 | 1.02× | 0.182 → 0.150 |
| primes | 7.31 → 7.13 | -2.5% | 2560 → 2560 | +0.0% | 113.988 → 114.400 | 1.00× | 1.557 → 1.363 |
| calls | 7.43 → 7.32 | -1.4% | 2560 → 2560 | +0.0% | 11.927 → 11.908 | 1.00× | 0.167 → 0.171 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

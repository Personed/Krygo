# Native executable comparison

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T16:35:08+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 6.77 → 6.87 | +1.4% | 2560 → 2560 | +0.0% | 16.373 → 16.268 | 1.01× | 0.217 → 0.246 |
| fib | 6.87 → 6.83 | -0.6% | 2048 → 2048 | +0.0% | 13.635 → 13.636 | 1.00× | 0.132 → 0.188 |
| primes | 6.88 → 6.82 | -0.8% | 2560 → 2560 | +0.0% | 73.564 → 73.491 | 1.00× | 0.213 → 0.264 |
| calls | 6.69 → 6.80 | +1.6% | 2560 → 2560 | +0.0% | 12.138 → 12.097 | 1.00× | 0.111 → 0.076 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

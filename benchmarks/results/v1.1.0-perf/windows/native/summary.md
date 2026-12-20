# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:11:02+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 6.68 → 6.80 | +1.8% | 2560 → 2560 | +0.0% | 15.805 → 15.796 | 1.00× | 0.068 → 0.059 |
| fib | 6.59 → 6.74 | +2.3% | 2048 → 2048 | +0.0% | 13.410 → 13.417 | 1.00× | 0.105 → 0.097 |
| primes | 6.75 → 6.82 | +1.1% | 2560 → 2560 | +0.0% | 72.751 → 72.801 | 1.00× | 0.125 → 0.222 |
| calls | 6.69 → 6.84 | +2.3% | 2560 → 2560 | +0.0% | 12.048 → 12.036 | 1.00× | 0.090 → 0.095 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

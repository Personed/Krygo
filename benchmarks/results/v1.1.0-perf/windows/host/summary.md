# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:11:02+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 140.77 → 144.47 | +2.6% | 39936 → 39936 | +0.0% | 19.710 → 19.716 | 1.00× | 0.073 → 0.126 |
| fib | 134.26 → 140.88 | +4.9% | 39936 → 39936 | +0.0% | 14.646 → 14.576 | 1.00× | 0.110 → 0.045 |
| primes | 149.94 → 145.05 | -3.3% | 39936 → 39936 | +0.0% | 73.968 → 73.906 | 1.00× | 0.193 → 0.197 |
| laps | 307.88 → 306.28 | -0.5% | 46080 → 46080 | +0.0% | 41.683 → 41.605 | 1.00× | 0.213 → 0.148 |
| utf8 | 385.96 → 382.35 | -0.9% | 61952 → 61952 | +0.0% | 36.860 → 36.919 | 1.00× | 0.231 → 0.162 |
| list | 235.68 → 235.18 | -0.2% | 44032 → 44032 | +0.0% | 8.099 → 7.985 | 1.01× | 0.072 → 0.071 |
| map | 282.65 → 281.42 | -0.4% | 45568 → 45568 | +0.0% | 8.859 → 8.884 | 1.00× | 0.084 → 0.089 |
| strings | 321.57 → 321.49 | -0.0% | 48128 → 48128 | +0.0% | 27.752 → 27.555 | 1.01× | 0.143 → 0.066 |
| gc | 258.73 → 256.73 | -0.8% | 45568 → 45568 | +0.0% | 35.398 → 35.510 | 1.00× | 0.111 → 0.117 |
| inspect | 209.79 → 209.91 | +0.1% | 43008 → 43008 | +0.0% | 7.895 → 7.891 | 1.00× | 0.095 → 0.047 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

# C11 backend comparison

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T16:35:08+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 151.03 → 145.33 | -3.8% | 39936 → 39936 | +0.0% | 19.912 → 19.818 | 1.00× | 0.111 → 0.103 |
| fib | 140.34 → 136.76 | -2.6% | 39936 → 39936 | +0.0% | 15.041 → 15.086 | 1.00× | 0.252 → 0.318 |
| primes | 149.12 → 153.41 | +2.9% | 39936 → 39936 | +0.0% | 75.040 → 75.191 | 1.00× | 0.301 → 0.600 |
| laps | 311.79 → 305.53 | -2.0% | 46080 → 46080 | +0.0% | 42.428 → 42.683 | 0.99× | 0.244 → 0.432 |
| utf8 | 392.19 → 393.38 | +0.3% | 61952 → 61952 | +0.0% | 37.746 → 37.518 | 1.01× | 0.155 → 0.327 |
| list | 249.86 → 244.13 | -2.3% | 44032 → 44032 | +0.0% | 8.112 → 8.067 | 1.01× | 0.088 → 0.099 |
| map | 285.38 → 285.29 | -0.0% | 45568 → 45568 | +0.0% | 8.987 → 8.953 | 1.00× | 0.082 → 0.089 |
| strings | 322.43 → 324.17 | +0.5% | 48128 → 48128 | +0.0% | 27.951 → 27.915 | 1.00× | 0.207 → 0.175 |
| gc | 264.08 → 258.79 | -2.0% | 45568 → 45568 | +0.0% | 36.493 → 36.323 | 1.00× | 0.622 → 0.330 |
| inspect | 213.46 → 211.39 | -1.0% | 43008 → 43008 | +0.0% | 8.260 → 8.170 | 1.01× | 0.249 → 0.129 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

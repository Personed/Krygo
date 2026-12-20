# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:04:27+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 150.53 → 149.06 | -1.0% | 39936 → 39936 | +0.0% | 20.483 → 20.541 | 1.00× | 0.246 → 0.217 |
| fib | 149.43 → 142.94 | -4.3% | 39936 → 39936 | +0.0% | 15.644 → 15.581 | 1.00× | 0.310 → 0.323 |
| primes | 155.74 → 154.12 | -1.0% | 39936 → 39936 | +0.0% | 75.537 → 75.529 | 1.00× | 0.227 → 0.345 |
| laps | 317.97 → 315.57 | -0.8% | 46080 → 46080 | +0.0% | 43.063 → 43.011 | 1.00× | 0.346 → 0.166 |
| utf8 | 401.96 → 394.96 | -1.7% | 61952 → 61952 | +0.0% | 38.059 → 38.242 | 1.00× | 0.212 → 0.206 |
| list | 249.69 → 249.16 | -0.2% | 44032 → 44032 | +0.0% | 8.356 → 8.315 | 1.00× | 0.130 → 0.149 |
| map | 295.11 → 299.75 | +1.6% | 45568 → 45568 | +0.0% | 9.567 → 9.521 | 1.00× | 0.239 → 0.149 |
| strings | 330.71 → 332.57 | +0.6% | 48128 → 48128 | +0.0% | 28.565 → 28.627 | 1.00× | 0.170 → 0.249 |
| gc | 266.35 → 267.79 | +0.5% | 45568 → 45568 | +0.0% | 36.576 → 36.815 | 0.99× | 0.185 → 0.295 |
| inspect | 222.08 → 217.63 | -2.0% | 43008 → 43008 | +0.0% | 8.286 → 8.311 | 1.00× | 0.163 → 0.193 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

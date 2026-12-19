# C11 backend comparison

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T22:11:27+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 94.18 → 94.39 | +0.2% | 39936 → 39936 | +0.0% | 14.619 → 14.591 | 1.00× | 0.179 → 0.138 |
| fib | 89.93 → 90.37 | +0.5% | 39936 → 39936 | +0.0% | 9.690 → 9.597 | 1.01× | 0.111 → 0.126 |
| primes | 98.27 → 97.28 | -1.0% | 39936 → 39936 | +0.0% | 55.427 → 55.423 | 1.00× | 0.992 → 0.672 |
| laps | 193.89 → 203.98 | +5.2% | 45568 → 46080 | +1.1% | 37.977 → 36.481 | 1.04× | 0.348 → 0.383 |
| utf8 | 251.16 → 249.41 | -0.7% | 61440 → 61952 | +0.8% | 22.367 → 21.780 | 1.03× | 0.182 → 0.092 |
| list | 153.30 → 152.29 | -0.7% | 44032 → 44032 | +0.0% | 5.205 → 5.261 | 0.99× | 0.088 → 0.121 |
| map | 181.74 → 183.04 | +0.7% | 45568 → 45568 | +0.0% | 5.728 → 5.742 | 1.00× | 0.095 → 0.110 |
| strings | 207.17 → 213.98 | +3.3% | 48128 → 48128 | +0.0% | 15.878 → 15.901 | 1.00× | 0.167 → 0.246 |
| gc | 167.18 → 167.05 | -0.1% | 45568 → 45568 | +0.0% | 22.715 → 23.291 | 0.98× | 0.518 → 0.438 |
| inspect | 135.48 → 134.95 | -0.4% | 43008 → 43008 | +0.0% | 5.042 → 4.979 | 1.01× | 0.072 → 0.062 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

# C11 backend comparison

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T21:03:28+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 107.34 → 107.46 | +0.1% | 39936 → 39936 | +0.0% | 16.154 → 16.066 | 1.01× | 0.395 → 0.226 |
| fib | 99.05 → 97.64 | -1.4% | 39936 → 39936 | +0.0% | 10.195 → 10.340 | 0.99× | 0.113 → 0.167 |
| primes | 110.65 → 110.09 | -0.5% | 39936 → 39936 | +0.0% | 58.328 → 58.290 | 1.00× | 0.142 → 0.229 |
| laps | 207.19 → 210.50 | +1.6% | 45568 → 45568 | +0.0% | 40.043 → 39.993 | 1.00× | 0.222 → 0.253 |
| utf8 | 265.08 → 265.35 | +0.1% | 61440 → 61440 | +0.0% | 24.458 → 24.386 | 1.00× | 0.356 → 0.403 |
| list | 169.50 → 171.67 | +1.3% | 44032 → 44032 | +0.0% | 6.100 → 6.109 | 1.00× | 0.159 → 0.159 |
| map | 196.55 → 198.33 | +0.9% | 45568 → 45568 | +0.0% | 6.340 → 6.371 | 1.00× | 0.084 → 0.125 |
| strings | 220.43 → 225.13 | +2.1% | 48128 → 48128 | +0.0% | 17.126 → 17.044 | 1.00× | 0.130 → 0.220 |
| gc | 181.72 → 185.67 | +2.2% | 45568 → 45568 | +0.0% | 25.707 → 25.439 | 1.01× | 0.319 → 0.445 |
| inspect | 153.77 → 158.29 | +2.9% | 43008 → 43008 | +0.0% | 6.173 → 6.196 | 1.00× | 0.064 → 0.129 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

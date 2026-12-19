# Native executable comparison

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T21:03:28+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 6.26 → 6.20 | -1.0% | 2560 → 2560 | +0.0% | 12.783 → 12.741 | 1.00× | 0.157 → 0.147 |
| fib | 6.01 → 6.14 | +2.2% | 2048 → 2048 | +0.0% | 9.907 → 9.932 | 1.00× | 0.073 → 0.116 |
| primes | 6.26 → 6.24 | -0.2% | 2560 → 2560 | +0.0% | 67.458 → 67.178 | 1.00× | 0.448 → 0.352 |
| calls | 6.06 → 6.18 | +1.9% | 2560 → 2560 | +0.0% | 8.422 → 8.456 | 1.00× | 0.073 → 0.145 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

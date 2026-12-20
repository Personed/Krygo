# Native executable comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T17:37:47+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 6.18 → 6.00 | -3.0% | 2560 → 2560 | +0.0% | 15.727 → 15.799 | 1.00× | 0.261 → 0.279 |
| fib | 6.30 → 6.26 | -0.6% | 2048 → 2048 | +0.0% | 12.383 → 12.347 | 1.00× | 0.577 → 0.519 |
| primes | 6.75 → 6.87 | +1.7% | 2560 → 2560 | +0.0% | 74.447 → 74.457 | 1.00× | 1.076 → 1.113 |
| calls | 6.63 → 6.52 | -1.7% | 2560 → 2560 | +0.0% | 9.791 → 9.694 | 1.01× | 0.138 → 0.145 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

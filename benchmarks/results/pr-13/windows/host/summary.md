# C11 backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T17:37:47+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 134.80 → 139.45 | +3.4% | 39936 → 39936 | +0.0% | 21.011 → 20.892 | 1.01× | 0.377 → 0.309 |
| fib | 129.20 → 129.42 | +0.2% | 39936 → 39936 | +0.0% | 13.328 → 13.174 | 1.01× | 0.430 → 0.466 |
| primes | 125.18 → 130.24 | +4.0% | 39936 → 39936 | +0.0% | 75.777 → 76.269 | 0.99× | 0.866 → 0.406 |
| laps | 270.83 → 274.20 | +1.2% | 46080 → 46080 | +0.0% | 50.370 → 50.009 | 1.01× | 1.002 → 1.018 |
| utf8 | 335.57 → 334.42 | -0.3% | 61952 → 61952 | +0.0% | 31.319 → 31.127 | 1.01× | 0.490 → 0.514 |
| list | 212.31 → 211.16 | -0.5% | 44032 → 44032 | +0.0% | 6.857 → 6.815 | 1.01× | 0.114 → 0.101 |
| map | 254.29 → 248.33 | -2.3% | 45568 → 45568 | +0.0% | 8.117 → 8.086 | 1.00× | 0.050 → 0.059 |
| strings | 286.64 → 288.59 | +0.7% | 48128 → 48128 | +0.0% | 22.322 → 22.145 | 1.01× | 0.319 → 0.488 |
| gc | 232.32 → 236.17 | +1.7% | 45568 → 45568 | +0.0% | 32.675 → 32.844 | 0.99× | 1.033 → 0.699 |
| inspect | 193.45 → 188.49 | -2.6% | 43008 → 43008 | +0.0% | 7.394 → 7.449 | 0.99× | 0.196 → 0.127 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

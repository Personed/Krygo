# C11 backend comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T18:17:34+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 150.47 → 147.61 | -1.9% | 39936 → 39936 | +0.0% | 20.282 → 20.312 | 1.00× | 0.236 → 0.252 |
| fib | 141.94 → 141.16 | -0.6% | 39936 → 39936 | +0.0% | 14.989 → 15.003 | 1.00× | 0.244 → 0.202 |
| primes | 152.70 → 156.17 | +2.3% | 39936 → 39936 | +0.0% | 75.355 → 75.331 | 1.00× | 0.137 → 0.447 |
| laps | 311.34 → 316.28 | +1.6% | 46080 → 46080 | +0.0% | 42.639 → 42.640 | 1.00× | 0.251 → 0.332 |
| utf8 | 395.00 → 398.81 | +1.0% | 61952 → 61952 | +0.0% | 50.750 → 50.968 | 1.00× | 0.364 → 0.367 |
| list | 245.32 → 243.17 | -0.9% | 44032 → 44032 | +0.0% | 8.184 → 8.186 | 1.00× | 0.082 → 0.057 |
| map | 288.11 → 286.78 | -0.5% | 45568 → 45568 | +0.0% | 9.286 → 9.236 | 1.01× | 0.218 → 0.138 |
| strings | 331.72 → 330.63 | -0.3% | 48128 → 48128 | +0.0% | 28.253 → 28.299 | 1.00× | 0.283 → 0.202 |
| gc | 263.74 → 263.37 | -0.1% | 45568 → 45568 | +0.0% | 36.012 → 36.179 | 1.00× | 0.221 → 0.257 |
| inspect | 217.21 → 214.67 | -1.2% | 43008 → 43008 | +0.0% | 8.808 → 8.622 | 1.02× | 0.458 → 0.243 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

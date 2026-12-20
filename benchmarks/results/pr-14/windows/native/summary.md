# Native executable comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T18:17:34+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 8.04 → 8.01 | -0.3% | 2560 → 2560 | +0.0% | 17.397 → 17.504 | 0.99× | 0.265 → 0.310 |
| fib | 8.15 → 7.98 | -2.1% | 2048 → 2048 | +0.0% | 14.587 → 14.677 | 0.99× | 0.173 → 0.352 |
| primes | 6.88 → 6.96 | +1.2% | 2560 → 2560 | +0.0% | 73.855 → 74.074 | 1.00× | 0.338 → 0.158 |
| calls | 7.08 → 7.22 | +1.9% | 2560 → 2560 | +0.0% | 12.390 → 12.315 | 1.01× | 0.121 → 0.159 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

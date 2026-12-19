# Native executable comparison

Baseline `2431e67637dbda441871bdc6407976b414a823af`

Candidate `72f3e04bcc88b18b88f43674223510601f3945ef`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T20:28:04+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 6.84 → 6.80 | -0.6% | 2560 → 2560 | +0.0% | 24.318 → 14.913 | 1.63× | 0.448 → 0.334 |
| fib | 6.88 → 6.88 | +0.0% | 2560 → 2048 | -20.0% | 14.467 → 11.551 | 1.25× | 0.116 → 0.143 |
| primes | 6.77 → 6.74 | -0.4% | 2560 → 2560 | +0.0% | 86.513 → 81.132 | 1.07× | 0.509 → 0.445 |
| calls | 7.22 → 7.16 | -0.8% | 2560 → 2560 | +0.0% | 13.730 → 10.476 | 1.31× | 0.172 → 0.173 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

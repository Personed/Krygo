# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T02:25:10+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 4.53 → 4.58 | +1.1% | 2560 → 2560 | +0.0% | 11.609 → 11.592 | 1.00× | 0.036 → 0.045 |
| fib | 4.56 → 4.57 | +0.3% | 2048 → 2048 | +0.0% | 8.870 → 8.811 | 1.01× | 0.057 → 0.046 |
| primes | 4.63 → 4.81 | +3.9% | 2560 → 2560 | +0.0% | 56.185 → 56.213 | 1.00× | 0.339 → 0.598 |
| calls | 4.69 → 4.69 | +0.1% | 2560 → 2560 | +0.0% | 7.550 → 7.574 | 1.00× | 0.073 → 0.075 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

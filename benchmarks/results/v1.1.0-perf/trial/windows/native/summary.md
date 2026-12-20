# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:04:27+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 7.11 → 7.16 | +0.7% | 2560 → 2560 | +0.0% | 16.442 → 16.425 | 1.00× | 0.159 → 0.127 |
| fib | 7.31 → 7.38 | +0.9% | 2048 → 2048 | +0.0% | 13.870 → 13.945 | 0.99× | 0.138 → 0.218 |
| primes | 7.27 → 7.42 | +2.1% | 2560 → 2560 | +0.0% | 74.301 → 74.287 | 1.00× | 0.250 → 0.287 |
| calls | 6.92 → 7.08 | +2.4% | 2560 → 2560 | +0.0% | 12.506 → 12.570 | 0.99× | 0.081 → 0.148 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

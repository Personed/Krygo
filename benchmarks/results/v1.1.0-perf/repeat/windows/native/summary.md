# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:58:09+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 6.89 → 6.94 | +0.8% | 2560 → 2560 | +0.0% | 16.251 → 16.230 | 1.00× | 0.221 → 0.219 |
| fib | 8.08 → 8.19 | +1.3% | 2048 → 2048 | +0.0% | 14.100 → 14.102 | 1.00× | 0.205 → 0.195 |
| primes | 7.20 → 7.32 | +1.7% | 2560 → 2560 | +0.0% | 74.051 → 74.032 | 1.00× | 0.419 → 0.298 |
| calls | 6.89 → 7.11 | +3.2% | 2560 → 2560 | +0.0% | 12.324 → 12.511 | 0.99× | 0.159 → 0.154 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

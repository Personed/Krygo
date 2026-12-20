# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

Intel64 Family 6 Model 207 Stepping 2, GenuineIntel · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:54:14+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 7.37 → 7.38 | +0.1% | 2560 → 2560 | +0.0% | 24.384 → 24.341 | 1.00× | 0.099 → 0.158 |
| fib | 7.22 → 7.35 | +1.8% | 2048 → 2048 | +0.0% | 14.400 → 14.280 | 1.01× | 0.098 → 0.096 |
| primes | 7.22 → 7.46 | +3.4% | 2560 → 2560 | +0.0% | 81.312 → 81.243 | 1.00× | 0.323 → 0.408 |
| calls | 7.01 → 7.13 | +1.7% | 2560 → 2560 | +0.0% | 12.146 → 12.009 | 1.01× | 0.134 → 0.151 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

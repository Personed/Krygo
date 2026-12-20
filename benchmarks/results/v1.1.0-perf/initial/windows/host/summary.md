# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

Intel64 Family 6 Model 207 Stepping 2, GenuineIntel · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:54:14+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 143.70 → 145.69 | +1.4% | 39936 → 39936 | +0.0% | 23.591 → 23.694 | 1.00× | 0.160 → 0.110 |
| fib | 136.39 → 136.61 | +0.2% | 39936 → 39936 | +0.0% | 15.813 → 15.867 | 1.00× | 0.138 → 0.102 |
| primes | 148.70 → 146.15 | -1.7% | 39936 → 39936 | +0.0% | 82.139 → 82.266 | 1.00× | 0.324 → 0.285 |
| laps | 304.86 → 307.81 | +1.0% | 46080 → 46080 | +0.0% | 55.439 → 55.661 | 1.00× | 0.532 → 0.382 |
| utf8 | 391.51 → 383.70 | -2.0% | 61952 → 61952 | +0.0% | 38.200 → 38.315 | 1.00× | 0.299 → 0.403 |
| list | 240.08 → 239.01 | -0.4% | 44032 → 44032 | +0.0% | 8.648 → 8.684 | 1.00× | 0.148 → 0.100 |
| map | 284.81 → 281.39 | -1.2% | 45568 → 45568 | +0.0% | 11.281 → 11.323 | 1.00× | 0.148 → 0.107 |
| strings | 321.53 → 321.99 | +0.1% | 48128 → 48128 | +0.0% | 25.786 → 25.556 | 1.01× | 0.175 → 0.215 |
| gc | 260.11 → 259.99 | -0.0% | 45568 → 45568 | +0.0% | 38.774 → 38.849 | 1.00× | 0.472 → 0.231 |
| inspect | 210.46 → 211.10 | +0.3% | 43008 → 43008 | +0.0% | 8.753 → 8.737 | 1.00× | 0.083 → 0.092 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

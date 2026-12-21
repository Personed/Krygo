# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T03:12:09+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 5.32 → 5.33 | +0.3% | 2560 → 2560 | +0.0% | 13.521 → 13.410 | 1.01× | 0.119 → 0.129 |
| fib | 5.31 → 5.29 | -0.3% | 2048 → 2048 | +0.0% | 10.947 → 10.973 | 1.00× | 0.054 → 0.052 |
| primes | 5.33 → 5.37 | +0.8% | 2560 → 2560 | +0.0% | 63.799 → 63.979 | 1.00× | 0.164 → 0.261 |
| calls | 5.29 → 5.36 | +1.3% | 2560 → 2560 | +0.0% | 9.448 → 9.409 | 1.00× | 0.111 → 0.096 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

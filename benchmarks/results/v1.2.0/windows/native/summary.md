# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T00:39:43+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 5.91 → 5.77 | -2.4% | 2560 → 2560 | +0.0% | 13.288 → 13.207 | 1.01× | 0.079 → 0.071 |
| fib | 5.26 → 5.29 | +0.6% | 2048 → 2048 | +0.0% | 11.004 → 10.989 | 1.00× | 0.134 → 0.081 |
| primes | 5.28 → 5.29 | +0.2% | 2560 → 2560 | +0.0% | 63.752 → 63.693 | 1.00× | 0.129 → 0.051 |
| calls | 5.40 → 5.34 | -1.1% | 2560 → 2560 | +0.0% | 9.377 → 9.348 | 1.00× | 0.058 → 0.074 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

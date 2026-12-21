# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T02:08:36+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 4.48 → 4.58 | +2.3% | 33298 → 33298 | +0.0% | 15.730 → 17.030 | 0.92× | 0.821 → 1.784 |
| fib | 4.63 → 4.49 | -3.1% | 33298 → 33298 | +0.0% | 9.691 → 10.336 | 0.94× | 1.296 → 1.774 |
| primes | 8.24 → 6.94 | -15.8% | 33298 → 33298 | +0.0% | 53.857 → 58.470 | 0.92× | 7.608 → 12.221 |
| calls | 6.13 → 5.70 | -7.0% | 33298 → 33298 | +0.0% | 13.474 → 14.443 | 0.93× | 1.638 → 1.980 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

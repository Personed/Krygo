# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-21T02:07:06+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 0.67 → 0.71 | +5.1% | 726 → 726 | +0.0% | 13.287 → 13.283 | 1.00× | 0.030 → 0.024 |
| fib | 0.67 → 0.69 | +2.5% | 553 → 553 | +0.0% | 5.175 → 5.172 | 1.00× | 0.011 → 0.015 |
| primes | 0.71 → 0.72 | +1.8% | 673 → 673 | +0.0% | 56.027 → 55.934 | 1.00× | 0.082 → 0.099 |
| calls | 0.69 → 0.71 | +2.7% | 625 → 625 | +0.0% | 4.124 → 4.120 | 1.00× | 0.012 → 0.009 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

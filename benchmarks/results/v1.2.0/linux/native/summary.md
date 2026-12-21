# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T01:12:19+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 0.95 → 0.97 | +2.2% | 726 → 726 | +0.0% | 8.595 → 8.589 | 1.00× | 0.009 → 0.006 |
| fib | 0.94 → 0.98 | +3.3% | 553 → 553 | +0.0% | 6.366 → 6.365 | 1.00× | 0.010 → 0.006 |
| primes | 0.96 → 0.98 | +2.3% | 673 → 673 | +0.0% | 58.268 → 58.255 | 1.00× | 0.041 → 0.037 |
| calls | 0.97 → 1.00 | +3.0% | 625 → 625 | +0.0% | 4.813 → 4.810 | 1.00× | 0.006 → 0.007 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

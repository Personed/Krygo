# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T02:24:21+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.12 → 1.13 | +0.6% | 726 → 726 | +0.0% | 9.792 → 9.795 | 1.00× | 0.006 → 0.011 |
| fib | 1.11 → 1.13 | +2.3% | 553 → 553 | +0.0% | 7.364 → 7.351 | 1.00× | 0.013 → 0.012 |
| primes | 1.13 → 1.14 | +1.5% | 673 → 673 | +0.0% | 66.505 → 66.526 | 1.00× | 0.069 → 0.046 |
| calls | 1.12 → 1.15 | +3.1% | 625 → 625 | +0.0% | 5.492 → 5.493 | 1.00× | 0.013 → 0.012 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

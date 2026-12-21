# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T03:11:51+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.14 → 1.14 | +0.3% | 726 → 726 | +0.0% | 9.825 → 9.818 | 1.00× | 0.019 → 0.029 |
| fib | 1.12 → 1.12 | +0.2% | 553 → 553 | +0.0% | 7.376 → 7.372 | 1.00× | 0.014 → 0.014 |
| primes | 1.14 → 1.17 | +2.5% | 673 → 673 | +0.0% | 66.508 → 66.514 | 1.00× | 0.053 → 0.051 |
| calls | 1.13 → 1.13 | +0.2% | 625 → 625 | +0.0% | 5.533 → 5.514 | 1.00× | 0.024 → 0.018 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

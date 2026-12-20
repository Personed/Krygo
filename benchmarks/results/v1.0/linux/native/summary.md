# Native executable comparison

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

Intel(R) Xeon(R) 6973P-C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T08:10:43+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 0.69 → 0.70 | +1.4% | 726 → 726 | +0.0% | 12.344 → 12.354 | 1.00× | 0.022 → 0.013 |
| fib | 0.66 → 0.65 | -2.0% | 553 → 553 | +0.0% | 4.825 → 4.827 | 1.00× | 0.006 → 0.005 |
| primes | 0.67 → 0.67 | -0.4% | 673 → 673 | +0.0% | 51.802 → 51.791 | 1.00× | 0.070 → 0.095 |
| calls | 0.67 → 0.67 | +1.2% | 625 → 625 | +0.0% | 3.851 → 3.855 | 1.00× | 0.008 → 0.012 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

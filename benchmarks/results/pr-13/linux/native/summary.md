# Native executable comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-20T17:36:53+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 0.69 → 0.71 | +2.7% | 726 → 726 | +0.0% | 13.243 → 13.241 | 1.00× | 0.019 → 0.020 |
| fib | 0.68 → 0.66 | -2.5% | 553 → 553 | +0.0% | 5.161 → 5.159 | 1.00× | 0.013 → 0.006 |
| primes | 0.68 → 0.69 | +2.5% | 673 → 673 | +0.0% | 55.748 → 55.721 | 1.00× | 0.061 → 0.039 |
| calls | 0.69 → 0.68 | -1.6% | 625 → 625 | +0.0% | 4.119 → 4.120 | 1.00× | 0.007 → 0.017 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

# Native executable comparison

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-19T21:03:00+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 0.84 → 0.83 | -0.9% | 726 → 726 | +0.0% | 13.174 → 13.176 | 1.00× | 0.025 → 0.020 |
| fib | 0.77 → 0.75 | -3.1% | 553 → 553 | +0.0% | 5.168 → 5.163 | 1.00× | 0.015 → 0.014 |
| primes | 0.78 → 0.79 | +1.0% | 657 → 657 | +0.0% | 90.075 → 90.091 | 1.00× | 0.116 → 0.143 |
| calls | 0.78 → 0.76 | -2.2% | 625 → 625 | +0.0% | 4.180 → 4.278 | 0.98× | 0.053 → 0.060 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

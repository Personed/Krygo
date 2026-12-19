# Native executable comparison

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T21:03:42+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 4.81 → 4.82 | +0.4% | 33298 → 33298 | +0.0% | 16.972 → 16.582 | 1.02× | 2.119 → 1.671 |
| fib | 4.95 → 5.05 | +2.0% | 33298 → 33298 | +0.0% | 11.310 → 10.551 | 1.07× | 1.460 → 1.923 |
| primes | 6.15 → 5.68 | -7.5% | 33298 → 33298 | +0.0% | 51.624 → 49.179 | 1.05× | 5.400 → 7.029 |
| calls | 4.83 → 4.39 | -9.2% | 33298 → 33298 | +0.0% | 9.474 → 9.564 | 0.99× | 0.998 → 1.032 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

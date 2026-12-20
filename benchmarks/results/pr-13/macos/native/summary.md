# Native executable comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T17:38:14+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 5.64 → 5.73 | +1.6% | 33298 → 33298 | +0.0% | 16.621 → 16.979 | 0.98× | 0.607 → 1.081 |
| fib | 8.13 → 6.00 | -26.2% | 33298 → 33298 | +0.0% | 9.332 → 10.035 | 0.93× | 0.202 → 0.924 |
| primes | 5.09 → 5.12 | +0.6% | 33298 → 33298 | +0.0% | 48.133 → 42.018 | 1.15× | 4.905 → 2.256 |
| calls | 5.18 → 5.75 | +11.1% | 33298 → 33298 | +0.0% | 9.533 → 9.662 | 0.99× | 1.002 → 1.089 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

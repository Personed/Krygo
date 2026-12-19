# Native executable comparison

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T22:11:53+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 4.95 → 4.42 | -10.7% | 33298 → 33298 | +0.0% | 14.563 → 13.786 | 1.06× | 0.659 → 0.466 |
| fib | 4.78 → 4.23 | -11.6% | 33298 → 33298 | +0.0% | 7.550 → 7.407 | 1.02× | 0.270 → 0.276 |
| primes | 4.07 → 3.60 | -11.7% | 33298 → 33298 | +0.0% | 38.312 → 39.581 | 0.97× | 1.178 → 1.002 |
| calls | 6.28 → 4.84 | -23.0% | 33298 → 33298 | +0.0% | 9.722 → 10.719 | 0.91× | 0.920 → 0.576 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

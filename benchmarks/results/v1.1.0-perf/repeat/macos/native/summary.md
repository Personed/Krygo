# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:58:17+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 4.33 → 4.78 | +10.2% | 33298 → 33298 | +0.0% | 19.461 → 19.025 | 1.02× | 2.281 → 1.729 |
| fib | 5.36 → 4.80 | -10.4% | 33298 → 33298 | +0.0% | 13.083 → 12.019 | 1.09× | 2.421 → 0.647 |
| primes | 5.46 → 6.25 | +14.4% | 33298 → 33298 | +0.0% | 64.202 → 59.547 | 1.08× | 8.744 → 5.417 |
| calls | 5.60 → 6.94 | +23.9% | 33298 → 33298 | +0.0% | 11.335 → 11.050 | 1.03× | 1.437 → 1.115 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

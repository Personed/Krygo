# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:54:21+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 4.51 → 4.44 | -1.7% | 33298 → 33298 | +0.0% | 17.231 → 17.339 | 0.99× | 2.568 → 2.436 |
| fib | 4.54 → 4.37 | -3.8% | 33298 → 33298 | +0.0% | 7.481 → 7.545 | 0.99× | 0.427 → 0.605 |
| primes | 3.91 → 3.72 | -4.8% | 33298 → 33298 | +0.0% | 41.379 → 42.053 | 0.98× | 0.793 → 2.099 |
| calls | 3.86 → 3.85 | -0.4% | 33298 → 33298 | +0.0% | 8.245 → 8.474 | 0.97× | 0.353 → 0.461 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

# Native executable comparison

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T16:33:51+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 3.10 → 3.41 | +10.1% | 33298 → 33298 | +0.0% | 12.216 → 12.208 | 1.00× | 0.099 → 0.087 |
| fib | 3.54 → 3.82 | +7.7% | 33298 → 33298 | +0.0% | 6.311 → 6.284 | 1.00× | 0.077 → 0.067 |
| primes | 2.72 → 2.70 | -0.8% | 33298 → 33298 | +0.0% | 36.876 → 37.238 | 0.99× | 1.306 → 1.053 |
| calls | 3.38 → 3.38 | +0.1% | 33298 → 33298 | +0.0% | 6.761 → 6.918 | 0.98× | 0.216 → 0.387 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

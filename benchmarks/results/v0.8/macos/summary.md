# C11 backend comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `8227553625314ed1c688273b020b76421855ddcc`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T19:59:12+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 95.18 → 97.98 | +2.9% | 33704 → 33704 | +0.0% | 16.825 → 16.806 | 1.00× | 1.514 → 1.281 |
| fib | 98.13 → 101.70 | +3.6% | 33704 → 33704 | +0.0% | 12.338 → 11.916 | 1.04× | 1.599 → 1.644 |
| primes | 108.08 → 109.26 | +1.1% | 33704 → 33704 | +0.0% | 41.087 → 40.453 | 1.02× | 2.791 → 2.085 |
| laps | 162.58 → 182.32 | +12.1% | 50872 → 50872 | +0.0% | 16.539 → 16.407 | 1.01× | 0.692 → 0.674 |
| utf8 | 211.34 → 217.54 | +2.9% | 67144 → 67144 | +0.0% | 30.166 → 29.212 | 1.03× | 2.790 → 3.714 |
| list | 133.71 → 126.40 | -5.5% | 50488 → 50488 | +0.0% | 2.804 → 2.943 | 0.95× | 0.201 → 0.394 |
| map | 147.45 → 137.34 | -6.9% | 50568 → 50568 | +0.0% | 4.464 → 4.119 | 1.08× | 0.218 → 0.347 |
| strings | 257.64 → 260.96 | +1.3% | 50600 → 50600 | +0.0% | 23.062 → 20.354 | 1.13× | 3.010 → 2.492 |
| gc | 234.63 → 194.68 | -17.0% | 50488 → 50488 | +0.0% | 19.049 → 21.593 | 0.88× | 2.779 → 3.849 |
| inspect | 195.62 → 203.05 | +3.8% | 50488 → 50488 | +0.0% | 10.933 → 5.044 | 2.17× | 1.369 → 0.853 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

# Native executable comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `8227553625314ed1c688273b020b76421855ddcc`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T19:59:12+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 124.23 → 9.09 | -92.7% | 33704 → 33298 | -1.2% | 20.845 → 29.058 | 0.72× | 1.964 → 3.031 |
| fib | 195.15 → 11.44 | -94.1% | 33704 → 33298 | -1.2% | 18.641 → 28.845 | 0.65× | 3.015 → 3.906 |
| primes | 114.41 → 5.89 | -94.9% | 33704 → 33298 | -1.2% | 54.380 → 88.292 | 0.62× | 5.999 → 6.413 |
| calls | 124.47 → 5.67 | -95.4% | 33704 → 33298 | -1.2% | 10.919 → 15.506 | 0.70× | 1.500 → 1.541 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

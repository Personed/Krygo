# Native executable comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `1003163a74ffe7251060f540dcaefecea906b76b`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T19:52:28+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 89.53 → 4.69 | -94.8% | 33704 → 33298 | -1.2% | 16.568 → 27.819 | 0.60× | 0.984 → 1.857 |
| fib | 86.79 → 5.09 | -94.1% | 33704 → 33298 | -1.2% | 9.801 → 13.701 | 0.72× | 0.279 → 1.037 |
| primes | 94.53 → 4.81 | -94.9% | 33704 → 33298 | -1.2% | 40.251 → 108.313 | 0.37× | 1.063 → 2.455 |
| calls | 79.97 → 4.52 | -94.3% | 33704 → 33298 | -1.2% | 7.717 → 15.404 | 0.50× | 0.216 → 0.189 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

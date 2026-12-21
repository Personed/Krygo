# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T03:12:04+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 7.76 → 5.72 | -26.3% | 33298 → 33298 | +0.0% | 26.950 → 26.108 | 1.03× | 2.259 → 3.199 |
| fib | 10.61 → 8.64 | -18.6% | 33298 → 33298 | +0.0% | 17.463 → 17.138 | 1.02× | 1.705 → 4.023 |
| primes | 6.64 → 7.73 | +16.6% | 33298 → 33298 | +0.0% | 70.072 → 68.301 | 1.03× | 5.684 → 5.851 |
| calls | 6.62 → 5.58 | -15.6% | 33298 → 33298 | +0.0% | 16.128 → 15.750 | 1.02× | 2.715 → 1.554 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T02:08:36+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 134.03 → 138.91 | +3.6% | 33704 → 33704 | +0.0% | 23.333 → 24.087 | 0.97× | 1.749 → 2.722 |
| fib | 192.21 → 176.49 | -8.2% | 33704 → 33704 | +0.0% | 18.956 → 19.581 | 0.97× | 2.346 → 2.526 |
| primes | 115.68 → 127.24 | +10.0% | 33704 → 33704 | +0.0% | 60.281 → 59.235 | 1.02× | 11.079 → 5.817 |
| laps | 264.70 → 264.58 | -0.0% | 50776 → 50776 | +0.0% | 18.252 → 18.708 | 0.98× | 1.787 → 2.480 |
| utf8 | 283.53 → 274.36 | -3.2% | 67144 → 67144 | +0.0% | 23.508 → 24.328 | 0.97× | 3.200 → 2.007 |
| list | 132.39 → 125.47 | -5.2% | 50488 → 50488 | +0.0% | 3.847 → 4.403 | 0.87× | 0.434 → 0.807 |
| map | 128.87 → 132.76 | +3.0% | 50568 → 50568 | +0.0% | 3.565 → 3.664 | 0.97× | 0.131 → 0.294 |
| strings | 197.55 → 228.74 | +15.8% | 50600 → 50600 | +0.0% | 18.274 → 16.237 | 1.13× | 0.724 → 1.122 |
| gc | 130.63 → 126.62 | -3.1% | 50488 → 50488 | +0.0% | 16.660 → 16.902 | 0.99× | 1.701 → 1.618 |
| inspect | 120.35 → 117.71 | -2.2% | 50488 → 50488 | +0.0% | 3.779 → 4.090 | 0.92× | 0.480 → 0.948 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

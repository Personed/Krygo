# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T02:25:51+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 95.11 → 82.01 | -13.8% | 33704 → 33704 | +0.0% | 19.505 → 19.809 | 0.98× | 1.059 → 1.996 |
| fib | 91.77 → 98.97 | +7.9% | 33704 → 33704 | +0.0% | 11.357 → 11.696 | 0.97× | 1.571 → 1.511 |
| primes | 130.08 → 148.17 | +13.9% | 33704 → 33704 | +0.0% | 67.191 → 73.194 | 0.92× | 6.014 → 6.415 |
| laps | 357.02 → 390.99 | +9.5% | 50776 → 50776 | +0.0% | 35.203 → 36.262 | 0.97× | 9.683 → 11.457 |
| utf8 | 291.25 → 317.95 | +9.2% | 67144 → 67144 | +0.0% | 30.347 → 31.276 | 0.97× | 5.506 → 4.842 |
| list | 168.95 → 169.32 | +0.2% | 50488 → 50488 | +0.0% | 2.915 → 3.589 | 0.81× | 0.469 → 1.239 |
| map | 134.22 → 146.22 | +8.9% | 50568 → 50568 | +0.0% | 4.141 → 3.702 | 1.12× | 0.445 → 0.673 |
| strings | 233.11 → 248.25 | +6.5% | 50600 → 50600 | +0.0% | 16.222 → 14.103 | 1.15× | 0.323 → 0.286 |
| gc | 119.53 → 117.53 | -1.7% | 50488 → 50488 | +0.0% | 17.161 → 18.412 | 0.93× | 1.689 → 1.888 |
| inspect | 99.35 → 100.90 | +1.6% | 50488 → 50488 | +0.0% | 2.063 → 2.105 | 0.98× | 0.082 → 0.106 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

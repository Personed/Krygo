# C11 backend comparison

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `f927e329963c0e883a61a2e38f25339d46456ee7`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T21:39:25+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 102.66 → 106.95 | +4.2% | 33704 → 33704 | +0.0% | 22.381 → 20.587 | 1.09× | 2.906 → 3.038 |
| fib | 148.89 → 133.94 | -10.0% | 33704 → 33704 | +0.0% | 16.491 → 16.969 | 0.97× | 3.180 → 2.163 |
| primes | 149.54 → 148.74 | -0.5% | 33704 → 33704 | +0.0% | 69.777 → 68.111 | 1.02× | 9.857 → 7.049 |
| laps | 252.84 → 293.11 | +15.9% | 50872 → 50872 | +0.0% | 30.898 → 33.547 | 0.92× | 4.604 → 4.060 |
| utf8 | 254.54 → 280.32 | +10.1% | 67144 → 67144 | +0.0% | 29.461 → 28.646 | 1.03× | 3.936 → 2.900 |
| list | 134.06 → 126.99 | -5.3% | 50488 → 50488 | +0.0% | 3.575 → 3.647 | 0.98× | 0.557 → 0.791 |
| map | 203.72 → 205.59 | +0.9% | 50568 → 50568 | +0.0% | 7.344 → 7.301 | 1.01× | 1.519 → 1.102 |
| strings | 270.52 → 272.07 | +0.6% | 50600 → 50600 | +0.0% | 25.260 → 22.650 | 1.12× | 3.322 → 4.264 |
| gc | 152.30 → 161.81 | +6.2% | 50488 → 50488 | +0.0% | 18.338 → 19.268 | 0.95× | 1.786 → 2.467 |
| inspect | 106.31 → 123.40 | +16.1% | 50488 → 50488 | +0.0% | 2.466 → 2.430 | 1.01× | 0.229 → 0.199 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

# Native executable comparison

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `031c2bccb292ad5278d9e50816957a9569dfc6cd`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T21:35:18+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 10 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.62 → 1.17 | -27.8% | 726 → 726 | +0.0% | 8.631 → 8.711 | 0.99× | 0.249 → 0.335 |
| fib | 3.25 → 2.63 | -18.9% | 553 → 553 | +0.0% | 5.319 → 5.332 | 1.00× | 0.189 → 0.253 |
| primes | 2.28 → 1.30 | -43.1% | 657 → 657 | +0.0% | 66.491 → 66.436 | 1.00× | 3.991 → 4.005 |
| calls | 1.25 → 1.77 | +42.0% | 625 → 625 | +0.0% | 3.672 → 3.676 | 1.00× | 0.092 → 0.109 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

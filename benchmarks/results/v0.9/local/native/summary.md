# Native executable comparison

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `d699df078a04db04ab10f07ccf97f5611608ead5`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T21:00:23+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 10 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.69 → 1.48 | -12.1% | 726 → 726 | +0.0% | 8.425 → 8.313 | 1.01× | 0.326 → 0.328 |
| fib | 1.04 → 0.99 | -4.9% | 553 → 553 | +0.0% | 5.568 → 5.416 | 1.03× | 0.305 → 0.173 |
| primes | 1.61 → 1.04 | -35.7% | 657 → 657 | +0.0% | 69.132 → 68.340 | 1.01× | 2.318 → 1.889 |
| calls | 2.16 → 1.72 | -20.6% | 625 → 625 | +0.0% | 3.799 → 3.656 | 1.04× | 0.215 → 0.138 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

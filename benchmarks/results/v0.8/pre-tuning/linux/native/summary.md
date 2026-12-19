# Native executable comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `1003163a74ffe7251060f540dcaefecea906b76b`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T19:51:48+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.11 → 1.15 | +3.7% | 939 → 939 | +0.0% | 16.856 → 16.765 | 1.01× | 0.461 → 0.468 |
| fib | 0.99 → 1.00 | +0.3% | 653 → 653 | +0.0% | 7.378 → 7.358 | 1.00× | 0.077 → 0.071 |
| primes | 1.02 → 1.00 | -2.5% | 980 → 980 | +0.0% | 63.755 → 63.685 | 1.00× | 1.198 → 1.247 |
| calls | 1.76 → 1.79 | +1.8% | 739 → 787 | +6.5% | 9.554 → 5.874 | 1.63× | 0.081 → 0.039 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

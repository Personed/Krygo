# Native executable comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `8227553625314ed1c688273b020b76421855ddcc`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T19:58:39+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.06 → 1.08 | +1.4% | 939 → 930 | -1.0% | 15.909 → 15.562 | 1.02× | 0.016 → 0.018 |
| fib | 1.04 → 1.03 | -0.9% | 653 → 653 | +0.0% | 10.077 → 10.078 | 1.00× | 0.028 → 0.038 |
| primes | 1.05 → 1.07 | +1.9% | 980 → 970 | -1.0% | 70.230 → 71.053 | 0.99× | 0.050 → 0.070 |
| calls | 1.07 → 1.08 | +1.0% | 739 → 772 | +4.5% | 16.732 → 7.957 | 2.10× | 0.021 → 0.015 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

# Native executable comparison

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T22:10:40+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 0.96 → 0.84 | -11.9% | 726 → 726 | +0.0% | 7.207 → 7.198 | 1.00× | 0.013 → 0.010 |
| fib | 0.91 → 0.81 | -11.4% | 553 → 553 | +0.0% | 4.690 → 4.707 | 1.00× | 0.030 → 0.022 |
| primes | 0.95 → 0.85 | -11.0% | 657 → 673 | +2.4% | 55.899 → 48.492 | 1.15× | 0.236 → 0.245 |
| calls | 0.92 → 0.81 | -12.0% | 625 → 625 | +0.0% | 3.314 → 3.255 | 1.02× | 0.029 → 0.029 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

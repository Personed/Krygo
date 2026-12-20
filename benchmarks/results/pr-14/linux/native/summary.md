# Native executable comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T18:15:25+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 0.80 → 0.81 | +1.3% | 726 → 726 | +0.0% | 7.234 → 7.256 | 1.00× | 0.034 → 0.042 |
| fib | 0.78 → 0.78 | +0.1% | 553 → 553 | +0.0% | 4.669 → 4.656 | 1.00× | 0.031 → 0.029 |
| primes | 0.83 → 0.83 | -0.5% | 673 → 673 | +0.0% | 48.637 → 49.124 | 0.99× | 0.320 → 0.725 |
| calls | 0.79 → 0.79 | +0.3% | 625 → 625 | +0.0% | 3.319 → 3.293 | 1.01× | 0.046 → 0.041 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

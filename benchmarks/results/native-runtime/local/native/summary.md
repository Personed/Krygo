# Native executable comparison

Baseline `2431e67637dbda441871bdc6407976b414a823af`

Candidate `a1c4b4ef64730d683c1d7240058ed34eb89d3d63`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T20:24:57+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 12 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.68 → 1.16 | -31.1% | 930 → 726 | -21.9% | 17.000 → 8.498 | 2.00× | 0.698 → 0.459 |
| fib | 0.99 → 1.35 | +36.1% | 653 → 553 | -15.3% | 7.998 → 5.592 | 1.43× | 0.350 → 0.295 |
| primes | 1.30 → 2.31 | +77.4% | 970 → 657 | -32.3% | 72.633 → 67.627 | 1.07× | 3.349 → 2.602 |
| calls | 1.39 → 1.28 | -8.2% | 772 → 625 | -19.0% | 5.960 → 3.911 | 1.52× | 0.314 → 0.289 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

# Native executable comparison

Baseline `2431e67637dbda441871bdc6407976b414a823af`

Candidate `d699df078a04db04ab10f07ccf97f5611608ead5`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T21:01:17+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.68 → 1.17 | -30.8% | 930 → 726 | -21.9% | 16.608 → 8.321 | 2.00× | 0.456 → 0.241 |
| fib | 0.92 → 0.98 | +7.1% | 653 → 553 | -15.3% | 7.677 → 5.473 | 1.40× | 0.191 → 0.273 |
| primes | 1.54 → 1.15 | -24.9% | 970 → 657 | -32.3% | 67.024 → 62.741 | 1.07× | 2.061 → 1.782 |
| calls | 2.59 → 1.26 | -51.4% | 772 → 625 | -19.0% | 5.940 → 3.865 | 1.54× | 0.305 → 0.183 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

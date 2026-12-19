# C11 backend comparison

Baseline `06abc23bee7246250a62ecd55526cf986c429828`

Candidate `98cbcf0b381c1b987707ce3cfffd5feca663cec8`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T16:13:40+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 155.82 → 129.53 | -16.9% | 51336 → 33736 | -34.3% | 25.940 → 19.702 | 1.32× | 1.889 → 1.405 |
| fib | 154.77 → 100.37 | -35.1% | 51736 → 33736 | -34.8% | 8.790 → 8.635 | 1.02× | 0.210 → 0.263 |
| primes | 133.51 → 107.63 | -19.4% | 51304 → 33736 | -34.2% | 40.500 → 40.706 | 0.99× | 2.462 → 3.475 |
| laps | 253.67 → 205.24 | -19.1% | 52584 → 50856 | -3.3% | 64.750 → 30.955 | 2.09× | 6.237 → 4.479 |
| utf8 | 353.31 → 244.36 | -30.8% | 102392 → 67144 | -34.4% | 74.862 → 56.860 | 1.32× | 14.910 → 7.993 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

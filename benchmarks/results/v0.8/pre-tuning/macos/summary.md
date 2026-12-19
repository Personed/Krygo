# C11 backend comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `1003163a74ffe7251060f540dcaefecea906b76b`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T19:52:28+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 81.13 → 82.23 | +1.4% | 33704 → 33704 | +0.0% | 15.328 → 15.274 | 1.00× | 0.201 → 0.241 |
| fib | 78.32 → 78.24 | -0.1% | 33704 → 33704 | +0.0% | 8.393 → 8.446 | 0.99× | 0.140 → 0.143 |
| primes | 82.03 → 81.65 | -0.5% | 33704 → 33704 | +0.0% | 39.420 → 39.719 | 0.99× | 0.350 → 0.219 |
| laps | 144.33 → 147.59 | +2.3% | 50872 → 50872 | +0.0% | 17.311 → 17.335 | 1.00× | 0.254 → 0.260 |
| utf8 | 190.08 → 189.49 | -0.3% | 67144 → 67144 | +0.0% | 23.137 → 22.396 | 1.03× | 0.261 → 0.210 |
| list | 109.82 → 110.09 | +0.2% | 50488 → 50488 | +0.0% | 2.588 → 2.583 | 1.00× | 0.076 → 0.079 |
| map | 133.28 → 130.05 | -2.4% | 50568 → 50568 | +0.0% | 4.110 → 3.594 | 1.14× | 0.211 → 0.206 |
| strings | 253.83 → 246.89 | -2.7% | 50600 → 50600 | +0.0% | 15.366 → 15.491 | 0.99× | 0.654 → 0.745 |
| gc | 141.95 → 149.84 | +5.6% | 50488 → 50488 | +0.0% | 21.533 → 23.223 | 0.93× | 2.907 → 3.482 |
| inspect | 122.73 → 112.54 | -8.3% | 50488 → 50488 | +0.0% | 8.858 → 2.904 | 3.05× | 0.349 → 0.090 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

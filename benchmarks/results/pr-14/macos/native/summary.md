# Native executable comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T18:17:38+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 3.62 → 3.22 | -11.0% | 33298 → 33298 | +0.0% | 20.446 → 21.824 | 0.94× | 3.100 → 2.565 |
| fib | 4.92 → 4.78 | -2.8% | 33298 → 33298 | +0.0% | 10.650 → 10.680 | 1.00× | 0.457 → 1.161 |
| primes | 3.87 → 4.40 | +13.7% | 33298 → 33298 | +0.0% | 46.130 → 46.410 | 0.99× | 3.190 → 2.709 |
| calls | 6.92 → 6.45 | -6.8% | 33298 → 33298 | +0.0% | 12.468 → 12.310 | 1.01× | 2.057 → 1.399 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

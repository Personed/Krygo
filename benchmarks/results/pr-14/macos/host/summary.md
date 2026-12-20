# C11 backend comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T18:17:38+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 78.97 → 81.83 | +3.6% | 33704 → 33704 | +0.0% | 16.952 → 16.544 | 1.02× | 1.722 → 1.467 |
| fib | 77.20 → 77.42 | +0.3% | 33704 → 33704 | +0.0% | 12.684 → 12.685 | 1.00× | 2.334 → 3.973 |
| primes | 90.47 → 86.81 | -4.0% | 33704 → 33704 | +0.0% | 55.335 → 54.119 | 1.02× | 5.294 → 5.633 |
| laps | 223.11 → 211.58 | -5.2% | 50776 → 50776 | +0.0% | 21.138 → 22.030 | 0.96× | 2.038 → 4.445 |
| utf8 | 282.47 → 351.43 | +24.4% | 67144 → 67144 | +0.0% | 32.332 → 32.080 | 1.01× | 2.997 → 2.154 |
| list | 188.76 → 169.56 | -10.2% | 50488 → 50488 | +0.0% | 4.278 → 3.990 | 1.07× | 1.164 → 0.724 |
| map | 168.08 → 172.04 | +2.4% | 50568 → 50568 | +0.0% | 3.839 → 3.536 | 1.09× | 0.497 → 0.327 |
| strings | 260.36 → 254.85 | -2.1% | 50600 → 50600 | +0.0% | 20.695 → 22.468 | 0.92× | 4.342 → 2.616 |
| gc | 164.03 → 149.25 | -9.0% | 50488 → 50488 | +0.0% | 19.334 → 21.670 | 0.89× | 2.319 → 4.128 |
| inspect | 147.07 → 129.85 | -11.7% | 50488 → 50488 | +0.0% | 2.850 → 2.832 | 1.01× | 0.528 → 0.469 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

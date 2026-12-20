# Default Rust backend comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T18:15:11+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 411.51 → 457.29 | +11.1% | 377600 → 377600 | +0.0% | 13.893 → 7.104 | 1.96× | 0.219 → 0.167 |
| primes | 409.41 → 418.46 | +2.2% | 377600 → 377600 | +0.0% | 32.548 → 32.472 | 1.00× | 1.072 → 1.191 |
| gc | 462.55 → 459.71 | -0.6% | 377600 → 377600 | +0.0% | 9.458 → 9.324 | 1.01× | 0.239 → 0.385 |
| list | 404.63 → 423.82 | +4.7% | 377600 → 377600 | +0.0% | 3.258 → 3.220 | 1.01× | 0.183 → 0.154 |
| inspect | 435.99 → 469.43 | +7.7% | 377600 → 377600 | +0.0% | 4.402 → 4.880 | 0.90× | 1.042 → 1.301 |
| fib | 411.21 → 436.20 | +6.1% | 377600 → 377600 | +0.0% | 5.679 → 5.115 | 1.11× | 0.443 → 0.527 |
| map | 520.20 → 475.07 | -8.7% | 378016 → 378016 | +0.0% | 4.180 → 4.178 | 1.00× | 0.647 → 0.770 |
| strings | 658.65 → 639.30 | -2.9% | 377600 → 377600 | +0.0% | 27.383 → 24.257 | 1.13× | 4.647 → 5.980 |
| utf8 | 547.61 → 477.54 | -12.8% | 394656 → 394656 | +0.0% | 20.002 → 20.532 | 0.97× | 0.583 → 0.449 |
| laps | 429.83 → 441.98 | +2.8% | 377680 → 377680 | +0.0% | 16.006 → 15.868 | 1.01× | 0.302 → 0.321 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

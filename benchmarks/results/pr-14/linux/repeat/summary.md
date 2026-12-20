# Default Rust backend comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T18:14:33+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 351.20 → 349.34 | -0.5% | 363632 → 363584 | -0.0% | 12.111 → 5.474 | 2.21× | 0.036 → 0.023 |
| primes | 354.75 → 356.55 | +0.5% | 363816 → 363816 | +0.0% | 42.846 → 42.899 | 1.00× | 0.061 → 0.079 |
| gc | 371.19 → 368.83 | -0.6% | 365304 → 365304 | +0.0% | 4.364 → 4.374 | 1.00× | 0.046 → 0.040 |
| list | 361.76 → 359.13 | -0.7% | 364224 → 363672 | -0.2% | 0.694 → 0.663 | 1.05× | 0.017 → 0.016 |
| inspect | 349.02 → 364.52 | +4.4% | 363552 → 363512 | -0.0% | 0.671 → 0.671 | 1.00× | 0.016 → 0.014 |
| fib | 351.75 → 360.28 | +2.4% | 364672 → 365904 | +0.3% | 3.589 → 2.764 | 1.30× | 0.024 → 0.015 |
| map | 420.76 → 424.14 | +0.8% | 380832 → 380832 | +0.0% | 0.863 → 0.872 | 0.99× | 0.017 → 0.022 |
| strings | 404.20 → 397.32 | -1.7% | 369952 → 369952 | +0.0% | 8.025 → 8.051 | 1.00× | 0.040 → 0.065 |
| utf8 | 379.00 → 378.87 | -0.0% | 381992 → 381992 | +0.0% | 15.372 → 15.359 | 1.00× | 0.092 → 0.091 |
| laps | 418.27 → 419.14 | +0.2% | 368216 → 368216 | +0.0% | 10.418 → 10.409 | 1.00× | 0.041 → 0.063 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

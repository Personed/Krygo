# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:01:05+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 353.00 → 355.25 | +0.6% | 363584 → 363584 | +0.0% | 5.218 → 5.195 | 1.00× | 0.030 → 0.018 |
| fib | 363.16 → 362.71 | -0.1% | 365904 → 365904 | +0.0% | 2.737 → 2.744 | 1.00× | 0.018 → 0.013 |
| primes | 356.90 → 360.92 | +1.1% | 363816 → 363816 | +0.0% | 45.429 → 45.452 | 1.00× | 0.036 → 0.055 |
| laps | 388.11 → 389.95 | +0.5% | 368216 → 368216 | +0.0% | 12.357 → 12.353 | 1.00× | 0.075 → 0.047 |
| utf8 | 361.93 → 360.96 | -0.3% | 381992 → 381992 | +0.0% | 15.863 → 15.613 | 1.02× | 0.102 → 0.107 |
| list | 365.90 → 367.58 | +0.5% | 363672 → 363672 | +0.0% | 0.887 → 0.878 | 1.01× | 0.022 → 0.022 |
| map | 433.78 → 435.37 | +0.4% | 380832 → 380832 | +0.0% | 1.147 → 1.132 | 1.01× | 0.023 → 0.015 |
| strings | 401.10 → 401.29 | +0.0% | 369952 → 369952 | +0.0% | 8.336 → 8.341 | 1.00× | 0.035 → 0.052 |
| gc | 378.73 → 378.18 | -0.1% | 365304 → 365304 | +0.0% | 4.942 → 4.984 | 0.99× | 0.076 → 0.080 |
| inspect | 366.99 → 367.19 | +0.1% | 363528 → 363528 | +0.0% | 0.871 → 0.875 | 0.99× | 0.018 → 0.018 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

INTEL(R) XEON(R) PLATINUM 8573C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:56:43+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 360.91 → 361.75 | +0.2% | 363584 → 363584 | +0.0% | 5.527 → 5.529 | 1.00× | 0.031 → 0.034 |
| fib | 368.18 → 366.52 | -0.5% | 365904 → 365904 | +0.0% | 3.085 → 3.093 | 1.00× | 0.015 → 0.032 |
| primes | 359.99 → 358.55 | -0.4% | 363816 → 363816 | +0.0% | 49.786 → 49.855 | 1.00× | 0.179 → 0.142 |
| laps | 405.67 → 403.94 | -0.4% | 368216 → 368216 | +0.0% | 10.573 → 10.585 | 1.00× | 0.061 → 0.064 |
| utf8 | 368.56 → 368.20 | -0.1% | 381992 → 381992 | +0.0% | 15.564 → 15.646 | 0.99× | 0.110 → 0.077 |
| list | 370.68 → 367.86 | -0.8% | 363672 → 363672 | +0.0% | 0.721 → 0.728 | 0.99× | 0.017 → 0.022 |
| map | 438.97 → 439.10 | +0.0% | 380832 → 380832 | +0.0% | 0.935 → 0.951 | 0.98× | 0.019 → 0.014 |
| strings | 400.01 → 399.98 | -0.0% | 369952 → 369952 | +0.0% | 7.704 → 7.717 | 1.00× | 0.049 → 0.036 |
| gc | 382.59 → 382.01 | -0.2% | 365304 → 365304 | +0.0% | 4.764 → 4.782 | 1.00× | 0.034 → 0.061 |
| inspect | 372.05 → 371.27 | -0.2% | 363528 → 363528 | +0.0% | 0.705 → 0.709 | 0.99× | 0.017 → 0.016 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

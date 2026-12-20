# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T22:07:51+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 278.86 → 278.54 | -0.1% | 363584 → 363584 | +0.0% | 4.614 → 4.608 | 1.00× | 0.038 → 0.020 |
| primes | 284.26 → 283.75 | -0.2% | 363816 → 363816 | +0.0% | 39.881 → 39.858 | 1.00× | 0.048 → 0.058 |
| gc | 292.97 → 292.65 | -0.1% | 365304 → 365304 | +0.0% | 4.005 → 4.009 | 1.00× | 0.020 → 0.019 |
| list | 282.36 → 281.61 | -0.3% | 363672 → 363672 | +0.0% | 0.727 → 0.726 | 1.00× | 0.009 → 0.010 |
| inspect | 286.74 → 287.25 | +0.2% | 363512 → 363512 | +0.0% | 0.709 → 0.710 | 1.00× | 0.010 → 0.008 |
| fib | 287.20 → 285.95 | -0.4% | 365904 → 365904 | +0.0% | 2.054 → 2.050 | 1.00× | 0.012 → 0.013 |
| map | 331.86 → 333.77 | +0.6% | 380832 → 380832 | +0.0% | 0.918 → 0.920 | 1.00× | 0.010 → 0.010 |
| strings | 309.37 → 307.62 | -0.6% | 369952 → 369952 | +0.0% | 6.544 → 6.547 | 1.00× | 0.056 → 0.049 |
| utf8 | 282.39 → 283.95 | +0.5% | 381992 → 381992 | +0.0% | 11.764 → 11.723 | 1.00× | 0.078 → 0.049 |
| laps | 312.95 → 314.08 | +0.4% | 368216 → 368216 | +0.0% | 8.119 → 8.089 | 1.00× | 0.034 → 0.020 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

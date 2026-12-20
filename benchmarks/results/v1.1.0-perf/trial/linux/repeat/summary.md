# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T22:00:57+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 328.75 → 327.91 | -0.3% | 363584 → 363584 | +0.0% | 5.135 → 5.144 | 1.00× | 0.026 → 0.021 |
| primes | 335.44 → 334.07 | -0.4% | 363816 → 363816 | +0.0% | 45.216 → 45.185 | 1.00× | 0.048 → 0.034 |
| gc | 344.93 → 346.19 | +0.4% | 365304 → 365304 | +0.0% | 4.859 → 4.817 | 1.01× | 0.055 → 0.093 |
| list | 332.22 → 333.71 | +0.4% | 363672 → 363672 | +0.0% | 0.832 → 0.830 | 1.00× | 0.013 → 0.011 |
| inspect | 337.25 → 337.43 | +0.1% | 363512 → 363512 | +0.0% | 0.834 → 0.830 | 1.00× | 0.010 → 0.010 |
| fib | 340.29 → 339.50 | -0.2% | 365904 → 365904 | +0.0% | 2.697 → 2.693 | 1.00× | 0.023 → 0.018 |
| map | 397.72 → 398.06 | +0.1% | 380832 → 380832 | +0.0% | 1.043 → 1.051 | 0.99× | 0.009 → 0.011 |
| strings | 364.57 → 364.80 | +0.1% | 369952 → 369952 | +0.0% | 8.212 → 8.441 | 0.97× | 0.042 → 0.041 |
| utf8 | 334.62 → 334.34 | -0.1% | 381992 → 381992 | +0.0% | 15.362 → 15.357 | 1.00× | 0.086 → 0.087 |
| laps | 367.88 → 366.92 | -0.3% | 368216 → 368216 | +0.0% | 12.199 → 12.198 | 1.00× | 0.045 → 0.036 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

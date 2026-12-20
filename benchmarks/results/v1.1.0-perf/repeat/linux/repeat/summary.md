# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:54:38+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 283.05 → 285.11 | +0.7% | 363584 → 363584 | +0.0% | 4.624 → 4.642 | 1.00× | 0.030 → 0.028 |
| primes | 287.97 → 287.31 | -0.2% | 363816 → 363816 | +0.0% | 39.888 → 39.898 | 1.00× | 0.071 → 0.065 |
| gc | 299.20 → 304.65 | +1.8% | 365304 → 365304 | +0.0% | 4.015 → 4.011 | 1.00× | 0.018 → 0.016 |
| list | 283.39 → 283.75 | +0.1% | 363672 → 363672 | +0.0% | 0.727 → 0.726 | 1.00× | 0.015 → 0.010 |
| inspect | 286.37 → 288.93 | +0.9% | 363512 → 363512 | +0.0% | 0.709 → 0.712 | 1.00× | 0.007 → 0.008 |
| fib | 290.77 → 292.62 | +0.6% | 365904 → 365904 | +0.0% | 2.071 → 2.066 | 1.00× | 0.022 → 0.024 |
| map | 343.16 → 341.24 | -0.6% | 380832 → 380832 | +0.0% | 0.907 → 0.910 | 1.00× | 0.011 → 0.015 |
| strings | 327.96 → 323.48 | -1.4% | 369952 → 369952 | +0.0% | 6.607 → 6.608 | 1.00× | 0.065 → 0.054 |
| utf8 | 299.00 → 298.51 | -0.2% | 381992 → 381992 | +0.0% | 11.757 → 11.706 | 1.00× | 0.050 → 0.067 |
| laps | 316.50 → 319.94 | +1.1% | 368216 → 368216 | +0.0% | 8.223 → 8.222 | 1.00× | 0.053 → 0.064 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

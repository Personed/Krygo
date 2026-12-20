# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T22:02:44+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 285.47 → 284.10 | -0.5% | 363584 → 363584 | +0.0% | 4.645 → 4.657 | 1.00× | 0.025 → 0.021 |
| fib | 293.58 → 294.26 | +0.2% | 365904 → 365904 | +0.0% | 2.059 → 2.070 | 0.99× | 0.018 → 0.018 |
| primes | 290.26 → 291.55 | +0.4% | 363816 → 363816 | +0.0% | 39.871 → 39.853 | 1.00× | 0.034 → 0.047 |
| laps | 312.09 → 313.27 | +0.4% | 368216 → 368216 | +0.0% | 8.103 → 8.105 | 1.00× | 0.033 → 0.030 |
| utf8 | 286.08 → 288.27 | +0.8% | 381992 → 381992 | +0.0% | 11.829 → 11.842 | 1.00× | 0.231 → 0.265 |
| list | 285.57 → 282.88 | -0.9% | 363672 → 363672 | +0.0% | 0.743 → 0.742 | 1.00× | 0.014 → 0.007 |
| map | 340.96 → 338.06 | -0.9% | 380832 → 380832 | +0.0% | 0.919 → 0.913 | 1.01× | 0.010 → 0.006 |
| strings | 311.27 → 310.03 | -0.4% | 369952 → 369952 | +0.0% | 6.529 → 6.567 | 0.99× | 0.033 → 0.047 |
| gc | 297.57 → 294.59 | -1.0% | 365304 → 365304 | +0.0% | 4.036 → 4.024 | 1.00× | 0.013 → 0.014 |
| inspect | 286.36 → 287.41 | +0.4% | 363528 → 363528 | +0.0% | 0.738 → 0.729 | 1.01× | 0.008 → 0.005 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

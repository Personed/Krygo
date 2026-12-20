# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T22:09:57+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 340.75 → 343.16 | +0.7% | 363584 → 363584 | +0.0% | 5.141 → 5.164 | 1.00× | 0.018 → 0.026 |
| fib | 351.06 → 350.75 | -0.1% | 365904 → 365904 | +0.0% | 2.744 → 2.734 | 1.00× | 0.018 → 0.016 |
| primes | 353.54 → 350.41 | -0.9% | 363816 → 363816 | +0.0% | 45.518 → 45.445 | 1.00× | 0.069 → 0.039 |
| laps | 380.28 → 380.76 | +0.1% | 368216 → 368216 | +0.0% | 12.387 → 12.409 | 1.00× | 0.052 → 0.064 |
| utf8 | 350.11 → 350.98 | +0.2% | 381992 → 381992 | +0.0% | 15.472 → 15.455 | 1.00× | 0.073 → 0.106 |
| list | 352.01 → 352.38 | +0.1% | 363672 → 363672 | +0.0% | 0.885 → 0.881 | 1.00× | 0.009 → 0.008 |
| map | 406.96 → 424.24 | +4.2% | 380832 → 380832 | +0.0% | 1.085 → 1.089 | 1.00× | 0.014 → 0.008 |
| strings | 385.91 → 385.32 | -0.2% | 369952 → 369952 | +0.0% | 8.260 → 8.255 | 1.00× | 0.023 → 0.042 |
| gc | 367.63 → 365.11 | -0.7% | 365304 → 365304 | +0.0% | 4.889 → 4.808 | 1.02× | 0.060 → 0.070 |
| inspect | 351.56 → 352.99 | +0.4% | 363528 → 363528 | +0.0% | 0.893 → 0.890 | 1.00× | 0.016 → 0.017 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

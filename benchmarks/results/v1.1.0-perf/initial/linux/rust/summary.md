# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:53:16+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 349.39 → 350.06 | +0.2% | 363584 → 363584 | +0.0% | 5.960 → 5.953 | 1.00× | 0.020 → 0.012 |
| fib | 363.44 → 363.96 | +0.1% | 365904 → 365904 | +0.0% | 2.649 → 2.649 | 1.00× | 0.017 → 0.019 |
| primes | 358.73 → 362.27 | +1.0% | 363816 → 363816 | +0.0% | 51.401 → 51.356 | 1.00× | 0.053 → 0.052 |
| laps | 395.47 → 394.20 | -0.3% | 368216 → 368216 | +0.0% | 10.411 → 10.445 | 1.00× | 0.042 → 0.041 |
| utf8 | 355.08 → 355.66 | +0.2% | 381992 → 381992 | +0.0% | 14.982 → 15.051 | 1.00× | 0.080 → 0.121 |
| list | 354.82 → 357.55 | +0.8% | 363672 → 363672 | +0.0% | 0.924 → 0.932 | 0.99× | 0.007 → 0.009 |
| map | 419.74 → 419.21 | -0.1% | 380832 → 380832 | +0.0% | 1.177 → 1.176 | 1.00× | 0.008 → 0.008 |
| strings | 396.82 → 397.09 | +0.1% | 369952 → 369952 | +0.0% | 8.023 → 8.025 | 1.00× | 0.028 → 0.025 |
| gc | 367.32 → 366.25 | -0.3% | 365304 → 365304 | +0.0% | 5.167 → 5.171 | 1.00× | 0.014 → 0.020 |
| inspect | 357.69 → 357.52 | -0.0% | 363528 → 363528 | +0.0% | 0.931 → 0.921 | 1.01× | 0.009 → 0.008 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

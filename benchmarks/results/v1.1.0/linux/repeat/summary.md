# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T20:58:42+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 272.48 → 271.47 | -0.4% | 363584 → 363584 | +0.0% | 4.607 → 4.611 | 1.00× | 0.016 → 0.023 |
| primes | 276.66 → 277.20 | +0.2% | 363816 → 363816 | +0.0% | 39.814 → 39.840 | 1.00× | 0.028 → 0.037 |
| gc | 287.62 → 287.40 | -0.1% | 365304 → 365304 | +0.0% | 4.001 → 3.998 | 1.00× | 0.013 → 0.017 |
| list | 277.43 → 276.18 | -0.4% | 363672 → 363672 | +0.0% | 0.711 → 0.710 | 1.00× | 0.013 → 0.010 |
| inspect | 279.56 → 279.05 | -0.2% | 363512 → 363512 | +0.0% | 0.710 → 0.718 | 0.99× | 0.013 → 0.010 |
| fib | 281.45 → 281.21 | -0.1% | 365904 → 365904 | +0.0% | 2.050 → 2.047 | 1.00× | 0.017 → 0.016 |
| map | 325.89 → 325.07 | -0.3% | 380832 → 380832 | +0.0% | 0.905 → 0.909 | 0.99× | 0.006 → 0.007 |
| strings | 303.59 → 301.09 | -0.8% | 369952 → 369952 | +0.0% | 6.526 → 6.515 | 1.00× | 0.024 → 0.022 |
| utf8 | 276.65 → 276.31 | -0.1% | 381992 → 381992 | +0.0% | 11.665 → 11.632 | 1.00× | 0.054 → 0.062 |
| laps | 303.16 → 304.19 | +0.3% | 368216 → 368216 | +0.0% | 8.099 → 8.122 | 1.00× | 0.016 → 0.032 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

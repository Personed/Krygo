# Default Rust backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-20T17:36:53+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 304.59 → 268.57 | -11.8% | 362208 → 363632 | +0.4% | 12.159 → 11.594 | 1.05× | 0.033 → 0.023 |
| fib | 308.54 → 271.65 | -12.0% | 363200 → 364672 | +0.4% | 2.296 → 2.591 | 0.89× | 0.010 → 0.014 |
| primes | 304.22 → 272.33 | -10.5% | 362192 → 363816 | +0.4% | 55.702 → 38.151 | 1.46× | 0.065 → 0.053 |
| laps | 341.27 → 300.51 | -11.9% | 368504 → 368216 | -0.1% | 10.114 → 7.602 | 1.33× | 0.026 → 0.027 |
| utf8 | 324.56 → 272.55 | -16.0% | 383144 → 381992 | -0.3% | 13.656 → 11.153 | 1.22× | 0.032 → 0.051 |
| list | 314.37 → 273.81 | -12.9% | 362512 → 364224 | +0.5% | 0.609 → 0.610 | 1.00× | 0.017 → 0.011 |
| map | 362.19 → 296.20 | -18.2% | 377648 → 380832 | +0.8% | 1.260 → 0.777 | 1.62× | 0.011 → 0.013 |
| strings | 345.59 → 296.60 | -14.2% | 367584 → 369952 | +0.6% | 6.786 → 5.822 | 1.17× | 0.017 → 0.022 |
| gc | 321.48 → 281.55 | -12.4% | 363712 → 365304 | +0.4% | 3.993 → 3.574 | 1.12× | 0.020 → 0.014 |
| inspect | 302.26 → 264.57 | -12.5% | 362192 → 363552 | +0.4% | 0.592 → 0.590 | 1.00× | 0.014 → 0.011 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

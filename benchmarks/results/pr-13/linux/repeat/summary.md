# Default Rust backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T17:35:25+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 377.08 → 333.25 | -11.6% | 362208 → 363632 | +0.4% | 12.940 → 12.260 | 1.06× | 0.024 → 0.028 |
| primes | 378.04 → 339.48 | -10.2% | 362192 → 363816 | +0.4% | 66.344 → 45.307 | 1.46× | 0.071 → 0.071 |
| gc | 403.41 → 351.88 | -12.8% | 363712 → 365304 | +0.4% | 6.103 → 4.864 | 1.25× | 0.011 → 0.081 |
| list | 391.04 → 340.82 | -12.8% | 362512 → 364224 | +0.5% | 0.882 → 0.889 | 0.99× | 0.008 → 0.009 |
| inspect | 377.77 → 332.70 | -11.9% | 362192 → 363552 | +0.4% | 0.861 → 0.868 | 0.99× | 0.010 → 0.009 |
| fib | 384.58 → 338.57 | -12.0% | 363200 → 364672 | +0.4% | 3.049 → 3.189 | 0.96× | 0.020 → 0.013 |
| map | 445.52 → 405.61 | -9.0% | 377648 → 380832 | +0.8% | 1.317 → 1.070 | 1.23× | 0.020 → 0.010 |
| strings | 429.95 → 369.74 | -14.0% | 367584 → 369952 | +0.6% | 9.188 → 8.244 | 1.11× | 0.033 → 0.040 |
| utf8 | 433.85 → 338.77 | -21.9% | 383144 → 381992 | -0.3% | 20.208 → 15.389 | 1.31× | 0.103 → 0.066 |
| laps | 425.73 → 373.70 | -12.2% | 368504 → 368216 | -0.1% | 15.805 → 12.271 | 1.29× | 0.093 → 0.045 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

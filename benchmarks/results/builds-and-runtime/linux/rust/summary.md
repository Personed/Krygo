# Default Rust backend comparison

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T22:10:40+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 430.96 → 346.44 | -19.6% | 375128 → 373064 | -0.6% | 12.756 → 13.235 | 0.96× | 0.265 → 0.284 |
| fib | 420.64 → 337.26 | -19.8% | 375096 → 373016 | -0.6% | 5.275 → 5.231 | 1.01× | 0.113 → 0.106 |
| primes | 437.20 → 344.14 | -21.3% | 375112 → 373048 | -0.6% | 50.093 → 50.002 | 1.00× | 1.154 → 1.257 |
| laps | 499.85 → 397.78 | -20.4% | 385816 → 381648 | -1.1% | 11.961 → 10.768 | 1.11× | 0.131 → 0.161 |
| utf8 | 494.56 → 405.56 | -18.0% | 398160 → 396368 | -0.5% | 16.782 → 14.810 | 1.13× | 0.236 → 0.174 |
| list | 445.03 → 359.01 | -19.3% | 376568 → 373688 | -0.8% | 3.336 → 0.706 | 4.72× | 0.020 → 0.006 |
| map | 494.91 → 397.81 | -19.6% | 393744 → 390832 | -0.7% | 1.252 → 1.282 | 0.98× | 0.021 → 0.053 |
| strings | 507.25 → 404.09 | -20.3% | 383832 → 380920 | -0.8% | 10.625 → 9.120 | 1.16× | 0.098 → 0.070 |
| gc | 474.61 → 372.74 | -21.5% | 379928 → 376344 | -0.9% | 936.942 → 8.194 | 114.34× | 6.690 → 0.069 |
| inspect | 433.96 → 346.92 | -20.1% | 375512 → 373512 | -0.5% | 1.251 → 1.234 | 1.01× | 0.012 → 0.011 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

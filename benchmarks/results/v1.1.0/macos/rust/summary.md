# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:01:54+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 455.26 → 466.09 | +2.4% | 377600 → 377600 | +0.0% | 8.080 → 8.698 | 0.93× | 0.606 → 1.109 |
| fib | 478.22 → 466.53 | -2.4% | 377600 → 377600 | +0.0% | 6.782 → 6.440 | 1.05× | 0.812 → 0.716 |
| primes | 506.72 → 497.82 | -1.8% | 377600 → 377600 | +0.0% | 34.210 → 34.009 | 1.01× | 3.136 → 2.793 |
| laps | 419.96 → 431.38 | +2.7% | 377680 → 377680 | +0.0% | 15.878 → 15.753 | 1.01× | 0.422 → 0.267 |
| utf8 | 405.20 → 391.48 | -3.4% | 394656 → 394656 | +0.0% | 21.302 → 21.368 | 1.00× | 1.470 → 1.848 |
| list | 410.65 → 410.66 | +0.0% | 377600 → 377600 | +0.0% | 3.002 → 3.096 | 0.97× | 0.195 → 0.163 |
| map | 430.31 → 433.22 | +0.7% | 378016 → 378016 | +0.0% | 3.235 → 3.189 | 1.01× | 0.075 → 0.057 |
| strings | 492.46 → 578.85 | +17.5% | 377600 → 377600 | +0.0% | 17.396 → 17.943 | 0.97× | 1.895 → 1.670 |
| gc | 456.49 → 439.53 | -3.7% | 377600 → 377600 | +0.0% | 9.634 → 9.616 | 1.00× | 0.142 → 0.171 |
| inspect | 405.18 → 404.62 | -0.1% | 377600 → 377600 | +0.0% | 3.383 → 3.139 | 1.08× | 0.303 → 0.254 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

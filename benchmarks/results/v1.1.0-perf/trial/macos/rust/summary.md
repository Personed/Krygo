# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:04:32+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 357.98 → 362.07 | +1.1% | 377600 → 377600 | +0.0% | 6.341 → 5.881 | 1.08× | 0.525 → 0.569 |
| fib | 370.36 → 351.59 | -5.1% | 377600 → 377600 | +0.0% | 3.954 → 4.748 | 0.83× | 0.299 → 0.503 |
| primes | 359.14 → 355.43 | -1.0% | 377600 → 377600 | +0.0% | 31.106 → 31.947 | 0.97× | 2.376 → 2.683 |
| laps | 463.37 → 543.23 | +17.2% | 377680 → 377680 | +0.0% | 18.436 → 18.196 | 1.01× | 1.771 → 1.873 |
| utf8 | 448.14 → 463.64 | +3.5% | 394656 → 394656 | +0.0% | 23.829 → 23.308 | 1.02× | 1.932 → 1.394 |
| list | 404.30 → 450.25 | +11.4% | 377600 → 377600 | +0.0% | 2.535 → 2.384 | 1.06× | 0.319 → 0.211 |
| map | 408.71 → 402.74 | -1.5% | 378016 → 378016 | +0.0% | 3.884 → 4.175 | 0.93× | 0.440 → 0.756 |
| strings | 421.15 → 429.42 | +2.0% | 377600 → 377600 | +0.0% | 16.845 → 17.074 | 0.99× | 0.512 → 0.595 |
| gc | 515.24 → 511.94 | -0.6% | 377600 → 377600 | +0.0% | 12.178 → 12.403 | 0.98× | 0.782 → 0.889 |
| inspect | 358.43 → 384.24 | +7.2% | 377600 → 377600 | +0.0% | 2.196 → 2.360 | 0.93× | 0.098 → 0.163 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T22:11:53+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 663.71 → 542.83 | -18.2% | 377760 → 377904 | +0.0% | 17.180 → 18.252 | 0.94× | 0.627 → 1.329 |
| fib | 588.83 → 515.26 | -12.5% | 377760 → 377904 | +0.0% | 9.553 → 9.428 | 1.01× | 1.426 → 1.237 |
| primes | 677.51 → 512.62 | -24.3% | 377760 → 377904 | +0.0% | 34.808 → 34.163 | 1.02× | 0.522 → 0.298 |
| laps | 689.41 → 577.90 | -16.2% | 394368 → 394512 | +0.0% | 33.909 → 33.244 | 1.02× | 2.363 → 3.367 |
| utf8 | 853.99 → 736.25 | -13.8% | 411344 → 411488 | +0.0% | 53.062 → 45.707 | 1.16× | 3.147 → 2.371 |
| list | 738.19 → 617.01 | -16.4% | 394272 → 377904 | -4.2% | 7.937 → 3.380 | 2.35× | 0.188 → 0.188 |
| map | 781.34 → 636.83 | -18.5% | 394672 → 394816 | +0.0% | 5.313 → 5.272 | 1.01× | 0.268 → 0.275 |
| strings | 802.29 → 684.04 | -14.7% | 394288 → 394432 | +0.0% | 45.231 → 39.244 | 1.15× | 2.508 → 1.437 |
| gc | 775.31 → 677.06 | -12.7% | 394272 → 394432 | +0.0% | 1536.955 → 34.299 | 44.81× | 36.454 → 0.632 |
| inspect | 735.41 → 577.62 | -21.5% | 394272 → 377904 | -4.2% | 4.518 → 4.464 | 1.01× | 0.075 → 0.079 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:10:41+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 445.66 → 442.47 | -0.7% | 377600 → 377600 | +0.0% | 7.357 → 7.248 | 1.01× | 0.217 → 0.321 |
| fib | 494.01 → 471.52 | -4.6% | 377600 → 377600 | +0.0% | 5.564 → 5.661 | 0.98× | 0.103 → 0.190 |
| primes | 440.42 → 448.86 | +1.9% | 377600 → 377600 | +0.0% | 33.720 → 33.848 | 1.00× | 0.406 → 0.878 |
| laps | 498.37 → 491.77 | -1.3% | 377680 → 377680 | +0.0% | 16.775 → 16.232 | 1.03× | 0.449 → 0.415 |
| utf8 | 434.50 → 490.78 | +13.0% | 394656 → 394656 | +0.0% | 21.554 → 20.278 | 1.06× | 1.160 → 0.991 |
| list | 575.07 → 538.36 | -6.4% | 377600 → 377600 | +0.0% | 3.687 → 3.714 | 0.99× | 0.106 → 0.166 |
| map | 492.95 → 491.19 | -0.4% | 378016 → 378016 | +0.0% | 4.205 → 4.307 | 0.98× | 0.224 → 0.183 |
| strings | 519.47 → 505.77 | -2.6% | 377600 → 377600 | +0.0% | 15.705 → 15.614 | 1.01× | 0.841 → 0.652 |
| gc | 498.54 → 455.62 | -8.6% | 377600 → 377600 | +0.0% | 11.677 → 12.060 | 0.97× | 0.875 → 1.378 |
| inspect | 501.88 → 477.12 | -4.9% | 377600 → 377600 | +0.0% | 3.702 → 3.526 | 1.05× | 0.409 → 0.258 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

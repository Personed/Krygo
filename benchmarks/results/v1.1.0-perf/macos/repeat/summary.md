# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:08:23+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 553.62 → 574.77 | +3.8% | 377600 → 377600 | +0.0% | 9.669 → 9.432 | 1.03× | 1.243 → 1.645 |
| primes | 585.08 → 573.99 | -1.9% | 377600 → 377600 | +0.0% | 54.771 → 50.157 | 1.09× | 12.402 → 7.337 |
| gc | 593.75 → 574.30 | -3.3% | 377600 → 377600 | +0.0% | 12.226 → 11.220 | 1.09× | 2.047 → 1.506 |
| list | 579.89 → 578.92 | -0.2% | 377600 → 377600 | +0.0% | 5.510 → 5.161 | 1.07× | 1.736 → 1.557 |
| inspect | 588.74 → 569.24 | -3.3% | 377600 → 377600 | +0.0% | 4.379 → 4.133 | 1.06× | 0.711 → 0.607 |
| fib | 628.38 → 611.05 | -2.8% | 377600 → 377600 | +0.0% | 8.665 → 8.959 | 0.97× | 1.422 → 2.023 |
| map | 577.59 → 598.59 | +3.6% | 378016 → 378016 | +0.0% | 6.051 → 5.914 | 1.02× | 1.256 → 1.596 |
| strings | 640.31 → 635.72 | -0.7% | 377600 → 377600 | +0.0% | 18.940 → 19.103 | 0.99× | 2.983 → 3.267 |
| utf8 | 561.07 → 562.69 | +0.3% | 394656 → 394656 | +0.0% | 24.469 → 27.664 | 0.88× | 3.125 → 4.347 |
| laps | 568.67 → 575.19 | +1.1% | 377680 → 377680 | +0.0% | 17.735 → 18.210 | 0.97× | 1.286 → 1.834 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

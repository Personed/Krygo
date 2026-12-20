# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:57:36+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 585.54 → 606.30 | +3.5% | 377600 → 377600 | +0.0% | 10.945 → 11.528 | 0.95× | 1.602 → 1.399 |
| primes | 730.31 → 749.28 | +2.6% | 377600 → 377600 | +0.0% | 43.154 → 42.830 | 1.01× | 2.773 → 6.235 |
| gc | 678.37 → 576.13 | -15.1% | 377600 → 377600 | +0.0% | 13.214 → 14.156 | 0.93× | 2.744 → 2.677 |
| list | 490.67 → 482.39 | -1.7% | 377600 → 377600 | +0.0% | 5.922 → 6.299 | 0.94× | 0.931 → 1.688 |
| inspect | 661.51 → 740.48 | +11.9% | 377600 → 377600 | +0.0% | 5.855 → 5.573 | 1.05× | 1.600 → 1.590 |
| fib | 812.67 → 828.34 | +1.9% | 377600 → 377600 | +0.0% | 8.921 → 9.158 | 0.97× | 1.607 → 1.326 |
| map | 724.81 → 720.24 | -0.6% | 378016 → 378016 | +0.0% | 7.417 → 7.215 | 1.03× | 1.454 → 1.352 |
| strings | 609.71 → 577.18 | -5.3% | 377600 → 377600 | +0.0% | 17.888 → 16.710 | 1.07× | 2.511 → 1.575 |
| utf8 | 577.86 → 572.04 | -1.0% | 394656 → 394656 | +0.0% | 24.283 → 24.482 | 0.99× | 3.422 → 2.511 |
| laps | 594.19 → 576.54 | -3.0% | 377680 → 377680 | +0.0% | 20.024 → 20.996 | 0.95× | 2.894 → 4.030 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

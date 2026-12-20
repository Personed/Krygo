# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:51:47+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 475.29 → 517.44 | +8.9% | 377600 → 377600 | +0.0% | 9.285 → 9.297 | 1.00× | 2.444 → 1.224 |
| primes | 554.29 → 547.35 | -1.3% | 377600 → 377600 | +0.0% | 46.150 → 45.909 | 1.01× | 5.702 → 3.914 |
| gc | 533.87 → 554.79 | +3.9% | 377600 → 377600 | +0.0% | 11.767 → 11.823 | 1.00× | 1.684 → 1.967 |
| list | 537.09 → 529.15 | -1.5% | 377600 → 377600 | +0.0% | 6.347 → 6.335 | 1.00× | 1.585 → 1.856 |
| inspect | 537.07 → 566.80 | +5.5% | 377600 → 377600 | +0.0% | 6.349 → 6.252 | 1.02× | 1.294 → 1.228 |
| fib | 502.69 → 494.10 | -1.7% | 377600 → 377600 | +0.0% | 8.497 → 8.309 | 1.02× | 0.682 → 1.050 |
| map | 509.96 → 508.60 | -0.3% | 378016 → 378016 | +0.0% | 4.664 → 4.087 | 1.14× | 1.186 → 0.847 |
| strings | 490.75 → 489.96 | -0.2% | 377600 → 377600 | +0.0% | 15.901 → 16.597 | 0.96× | 1.034 → 1.416 |
| utf8 | 504.27 → 469.69 | -6.9% | 394656 → 394656 | +0.0% | 24.902 → 26.365 | 0.94× | 3.195 → 2.832 |
| laps | 553.69 → 581.43 | +5.0% | 377680 → 377680 | +0.0% | 19.745 → 19.711 | 1.00× | 2.410 → 1.769 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

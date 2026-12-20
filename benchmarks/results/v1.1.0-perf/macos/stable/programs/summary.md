# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:11:12+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 563.45 → 559.10 | -0.8% | 377600 → 377600 | +0.0% | 10.598 → 10.596 | 1.00× | 0.939 → 0.999 |
| fib | 739.25 → 705.87 | -4.5% | 377600 → 377600 | +0.0% | 9.330 → 10.540 | 0.89× | 1.750 → 1.930 |
| vertice | 1698.99 → 1597.78 | -6.0% | 444096 → 444096 | +0.0% | 110.831 → 114.937 | 0.96× | 8.321 → 7.668 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

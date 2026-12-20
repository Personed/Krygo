# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:02:44+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 356.79 → 384.64 | +7.8% | 377600 → 377600 | +0.0% | 8.600 → 8.496 | 1.01× | 0.312 → 0.323 |
| fib | 344.39 → 346.76 | +0.7% | 377600 → 377600 | +0.0% | 5.467 → 5.412 | 1.01× | 1.145 → 1.219 |
| vertice | 796.29 → 834.44 | +4.8% | 444096 → 444096 | +0.0% | 67.794 → 67.269 | 1.01× | 2.760 → 3.707 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

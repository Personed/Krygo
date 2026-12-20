# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:00:42+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 719.95 → 726.31 | +0.9% | 377600 → 377600 | +0.0% | 10.903 → 11.275 | 0.97× | 1.539 → 1.554 |
| fib | 775.28 → 740.97 | -4.4% | 377600 → 377600 | +0.0% | 10.393 → 10.673 | 0.97× | 1.832 → 1.730 |
| vertice | 1439.21 → 1414.02 | -1.8% | 444096 → 444096 | +0.0% | 97.646 → 96.901 | 1.01× | 8.025 → 5.522 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

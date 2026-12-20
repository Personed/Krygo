# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:01:40+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 398.33 → 385.68 | -3.2% | 377600 → 377600 | +0.0% | 8.801 → 8.791 | 1.00× | 0.616 → 0.350 |
| fib | 374.57 → 397.48 | +6.1% | 377600 → 377600 | +0.0% | 5.386 → 6.420 | 0.84× | 1.243 → 1.166 |
| vertice | 897.02 → 975.04 | +8.7% | 444096 → 444096 | +0.0% | 88.159 → 86.322 | 1.02× | 8.781 → 8.169 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

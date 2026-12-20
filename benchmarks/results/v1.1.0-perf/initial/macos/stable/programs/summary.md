# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:54:38+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 595.28 → 545.94 | -8.3% | 377600 → 377600 | +0.0% | 9.297 → 9.586 | 0.97× | 1.078 → 1.310 |
| fib | 516.26 → 541.57 | +4.9% | 377600 → 377600 | +0.0% | 8.448 → 7.906 | 1.07× | 1.221 → 1.646 |
| vertice | 1340.17 → 1394.64 | +4.1% | 444096 → 444096 | +0.0% | 97.871 → 99.345 | 0.99× | 12.013 → 9.481 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

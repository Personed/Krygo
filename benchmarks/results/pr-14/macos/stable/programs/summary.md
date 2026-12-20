# Default Rust backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T18:17:42+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 477.39 → 404.54 | -15.3% | 377568 → 377600 | +0.0% | 17.335 → 10.179 | 1.70× | 2.316 → 1.655 |
| fib | 480.57 → 442.09 | -8.0% | 377584 → 377600 | +0.0% | 6.659 → 6.406 | 1.04× | 0.841 → 0.850 |
| vertice | 2113.88 → 1289.65 | -39.0% | 443936 → 444096 | +0.0% | 110.080 → 86.558 | 1.27× | 10.323 → 8.469 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

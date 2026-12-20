# Default Rust backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T18:16:22+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 397.30 → 355.03 | -10.6% | 362208 → 363584 | +0.4% | 13.423 → 5.623 | 2.39× | 0.057 → 0.052 |
| fib | 403.97 → 363.56 | -10.0% | 363200 → 365904 | +0.7% | 3.110 → 2.763 | 1.13× | 0.020 → 0.021 |
| vertice | 1483.85 → 939.26 | -36.7% | 460808 → 463768 | +0.6% | 92.705 → 78.859 | 1.18× | 5.780 → 8.694 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

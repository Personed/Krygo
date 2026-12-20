# Default Rust backend comparison · 2,097,152 entries

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T18:16:08+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 398.98 → 365.88 | -8.3% | 362192 → 363528 | +0.4% | 3.322 → 1.738 | 1.91× | 0.023 → 0.018 |
| list | 418.34 → 359.66 | -14.0% | 362528 → 363672 | +0.3% | 15.781 → 5.376 | 2.94× | 0.101 → 0.105 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

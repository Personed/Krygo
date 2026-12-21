# Default Rust backend comparison · 2,097,152 entries

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T00:37:32+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 453.78 → 466.98 | +2.9% | 377840 → 378048 | +0.1% | 7.083 → 7.106 | 1.00× | 1.542 → 1.328 |
| list | 429.28 → 471.46 | +9.8% | 377840 → 378048 | +0.1% | 11.020 → 11.714 | 0.94× | 1.333 → 0.934 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

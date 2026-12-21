# Default Rust backend comparison · 2,097,152 entries

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T00:36:56+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 320.10 → 328.29 | +2.6% | 362048 → 363648 | +0.4% | 1.877 → 1.931 | 0.97× | 0.016 → 0.021 |
| list | 317.40 → 325.04 | +2.4% | 362240 → 363840 | +0.4% | 4.327 → 4.299 | 1.01× | 0.005 → 0.011 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

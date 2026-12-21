# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T01:09:59+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 120 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 222.25 → 228.74 | +2.9% | 362048 → 363648 | +0.4% | 0.651 → 0.653 | 1.00× | 0.010 → 0.009 |
| list | 220.82 → 225.99 | +2.3% | 362240 → 363840 | +0.4% | 0.653 → 0.655 | 1.00× | 0.008 → 0.008 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

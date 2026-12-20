# Default Rust backend comparison

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T08:10:42+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| fib | 397.46 → 340.19 | -14.4% | 373016 → 362632 | -2.8% | 7.434 → 3.005 | 2.47× | 0.015 → 0.013 |
| map | 460.39 → 395.24 | -14.2% | 390832 → 378440 | -3.2% | 1.428 → 1.106 | 1.29× | 0.016 → 0.010 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

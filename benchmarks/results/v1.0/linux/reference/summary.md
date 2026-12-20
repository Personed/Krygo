# Default Rust backend comparison

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

Intel(R) Xeon(R) 6973P-C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T08:12:50+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| fib | 471.93 → 323.97 | -31.4% | 375096 → 362632 | -3.3% | 5.406 → 2.666 | 2.03× | 0.012 → 0.009 |
| map | 606.18 → 397.46 | -34.4% | 393744 → 378440 | -3.9% | 1.842 → 1.227 | 1.50× | 0.038 → 0.016 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

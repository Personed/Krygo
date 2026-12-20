# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

Intel(R) Xeon(R) 6973P-C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:51:48+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| fib | 273.26 → 275.04 | +0.7% | 365904 → 365904 | +0.0% | 2.020 → 2.015 | 1.00× | 0.014 → 0.013 |
| map | 316.94 → 327.90 | +3.5% | 380832 → 380832 | +0.0% | 0.712 → 0.714 | 1.00× | 0.013 → 0.015 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

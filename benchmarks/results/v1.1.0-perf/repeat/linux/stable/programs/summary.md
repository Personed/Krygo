# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:56:06+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 304.62 → 302.69 | -0.6% | 363584 → 363584 | +0.0% | 4.786 → 4.770 | 1.00× | 0.049 → 0.038 |
| fib | 319.83 → 317.70 | -0.7% | 365904 → 365904 | +0.0% | 2.095 → 2.098 | 1.00× | 0.028 → 0.030 |
| vertice | 800.55 → 799.35 | -0.1% | 463768 → 463768 | +0.0% | 65.166 → 64.572 | 1.01× | 1.116 → 0.767 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

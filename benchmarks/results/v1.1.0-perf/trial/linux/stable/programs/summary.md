# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T22:02:36+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 327.66 → 327.73 | +0.0% | 363584 → 363584 | +0.0% | 5.130 → 5.127 | 1.00× | 0.028 → 0.030 |
| fib | 339.17 → 339.17 | +0.0% | 365904 → 365904 | +0.0% | 2.697 → 2.698 | 1.00× | 0.020 → 0.014 |
| vertice | 879.53 → 876.75 | -0.3% | 463768 → 463768 | +0.0% | 77.560 → 77.725 | 1.00× | 1.699 → 1.507 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

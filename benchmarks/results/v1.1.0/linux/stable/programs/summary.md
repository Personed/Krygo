# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:00:05+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 273.40 → 274.13 | +0.3% | 363584 → 363584 | +0.0% | 4.605 → 4.607 | 1.00× | 0.019 → 0.016 |
| fib | 281.32 → 280.99 | -0.1% | 365904 → 365904 | +0.0% | 2.047 → 2.033 | 1.01× | 0.015 → 0.016 |
| vertice | 706.62 → 711.13 | +0.6% | 463768 → 463768 | +0.0% | 64.189 → 64.361 | 1.00× | 0.548 → 0.802 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

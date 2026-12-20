# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T20:58:21+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 120 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 278.67 → 280.04 | +0.5% | 363512 → 363512 | +0.0% | 0.719 → 0.717 | 1.00× | 0.012 → 0.007 |
| list | 277.91 → 276.48 | -0.5% | 363672 → 363672 | +0.0% | 0.718 → 0.718 | 1.00× | 0.011 → 0.012 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

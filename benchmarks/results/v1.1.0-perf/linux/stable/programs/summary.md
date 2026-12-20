# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T22:09:16+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 278.56 → 278.01 | -0.2% | 363584 → 363584 | +0.0% | 4.617 → 4.615 | 1.00× | 0.022 → 0.024 |
| fib | 287.27 → 290.25 | +1.0% | 365904 → 365904 | +0.0% | 2.071 → 2.069 | 1.00× | 0.022 → 0.017 |
| vertice | 731.42 → 728.02 | -0.5% | 463768 → 463768 | +0.0% | 68.371 → 66.982 | 1.02× | 4.692 → 3.602 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

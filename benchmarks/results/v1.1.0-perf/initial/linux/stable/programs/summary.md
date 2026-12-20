# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

INTEL(R) XEON(R) PLATINUM 8573C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:52:31+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 284.56 → 283.52 | -0.4% | 363584 → 363584 | +0.0% | 4.543 → 4.554 | 1.00× | 0.017 → 0.026 |
| fib | 293.05 → 295.60 | +0.9% | 365904 → 365904 | +0.0% | 2.554 → 2.558 | 1.00× | 0.022 → 0.017 |
| vertice | 782.46 → 779.34 | -0.4% | 463768 → 463768 | +0.0% | 62.755 → 63.341 | 0.99× | 0.749 → 1.263 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

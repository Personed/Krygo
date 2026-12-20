# Default Rust backend comparison · 2,097,152 entries

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

INTEL(R) XEON(R) PLATINUM 8573C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:50:54+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 300.69 → 301.98 | +0.4% | 363512 → 363512 | +0.0% | 1.476 → 1.482 | 1.00× | 0.017 → 0.015 |
| list | 296.10 → 296.32 | +0.1% | 363672 → 363672 | +0.0% | 3.802 → 3.799 | 1.00× | 0.025 → 0.024 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

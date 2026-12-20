# Default Rust backend comparison

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

Intel(R) Xeon(R) 6973P-C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T16:32:40+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| fib | 342.20 → 317.21 | -7.3% | 362632 → 363200 | +0.2% | 2.734 → 2.192 | 1.25× | 0.022 → 0.016 |
| map | 398.56 → 357.45 | -10.3% | 378440 → 377648 | -0.2% | 1.215 → 1.189 | 1.02× | 0.024 → 0.028 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

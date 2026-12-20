# Default Rust backend comparison · 2,097,152 entries

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:00:46+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 327.45 → 329.55 | +0.6% | 377600 → 377600 | +0.0% | 3.252 → 3.203 | 1.02× | 0.162 → 0.117 |
| list | 317.53 → 318.10 | +0.2% | 377600 → 377600 | +0.0% | 7.185 → 7.192 | 1.00× | 0.076 → 0.092 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

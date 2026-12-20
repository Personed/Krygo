# Default Rust backend comparison

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T16:33:51+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 394.66 → 369.05 | -6.5% | 377568 → 377568 | +0.0% | 10.583 → 10.431 | 1.01× | 0.356 → 0.176 |
| fib | 402.47 → 382.02 | -5.1% | 377584 → 377584 | +0.0% | 4.052 → 3.768 | 1.08× | 0.122 → 0.135 |
| primes | 406.16 → 379.53 | -6.6% | 377568 → 377568 | +0.0% | 35.640 → 36.462 | 0.98× | 0.580 → 0.623 |
| laps | 440.33 → 406.30 | -7.7% | 377680 → 377680 | +0.0% | 25.565 → 20.921 | 1.22× | 0.404 → 0.904 |
| utf8 | 413.40 → 380.18 | -8.0% | 394640 → 394624 | -0.0% | 30.918 → 25.079 | 1.23× | 0.440 → 0.721 |
| list | 406.53 → 371.37 | -8.6% | 377568 → 377584 | +0.0% | 2.074 → 2.050 | 1.01× | 0.024 → 0.025 |
| map | 434.33 → 406.69 | -6.4% | 377968 → 377968 | +0.0% | 3.646 → 3.548 | 1.03× | 0.132 → 0.092 |
| strings | 470.91 → 465.72 | -1.1% | 377584 → 377584 | +0.0% | 28.152 → 21.139 | 1.33× | 0.411 → 0.419 |
| gc | 500.98 → 515.56 | +2.9% | 377584 → 377584 | +0.0% | 26.026 → 14.598 | 1.78× | 2.128 → 1.681 |
| inspect | 497.16 → 454.94 | -8.5% | 377568 → 377584 | +0.0% | 2.229 → 2.178 | 1.02× | 0.172 → 0.112 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

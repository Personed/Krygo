# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T03:12:04+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 720.21 → 720.96 | +0.1% | 377840 → 377840 | +0.0% | 13.037 → 12.868 | 1.01× | 1.992 → 1.613 |
| fib | 693.18 → 700.98 | +1.1% | 377840 → 377840 | +0.0% | 7.486 → 7.845 | 0.95× | 1.237 → 1.710 |
| primes | 469.57 → 424.36 | -9.6% | 377840 → 377840 | +0.0% | 36.971 → 38.747 | 0.95× | 3.258 → 2.915 |
| laps | 632.51 → 581.38 | -8.1% | 378144 → 378144 | +0.0% | 13.383 → 14.458 | 0.93× | 2.004 → 1.320 |
| utf8 | 448.85 → 502.87 | +12.0% | 394896 → 394896 | +0.0% | 32.991 → 27.866 | 1.18× | 3.048 → 2.940 |
| list | 485.16 → 531.07 | +9.5% | 377840 → 377840 | +0.0% | 6.196 → 6.686 | 0.93× | 0.612 → 1.415 |
| map | 481.68 → 520.57 | +8.1% | 378256 → 378256 | +0.0% | 4.693 → 4.268 | 1.10× | 1.246 → 0.907 |
| strings | 606.18 → 653.72 | +7.8% | 377856 → 377856 | +0.0% | 21.051 → 19.403 | 1.08× | 3.841 → 3.606 |
| gc | 552.13 → 577.94 | +4.7% | 377840 → 377840 | +0.0% | 13.103 → 11.875 | 1.10× | 1.858 → 2.099 |
| inspect | 544.40 → 492.73 | -9.5% | 377840 → 377840 | +0.0% | 4.849 → 4.918 | 0.99× | 0.640 → 1.010 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

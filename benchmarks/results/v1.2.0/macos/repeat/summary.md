# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T02:06:31+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 512.94 → 506.41 | -1.3% | 377840 → 377840 | +0.0% | 9.517 → 8.839 | 1.08× | 1.445 → 1.713 |
| primes | 502.18 → 476.31 | -5.2% | 377840 → 377840 | +0.0% | 42.229 → 37.902 | 1.11× | 5.431 → 5.425 |
| gc | 541.68 → 586.51 | +8.3% | 377840 → 377840 | +0.0% | 13.812 → 15.614 | 0.88× | 2.660 → 3.388 |
| list | 580.34 → 583.08 | +0.5% | 377840 → 377840 | +0.0% | 5.770 → 5.731 | 1.01× | 1.561 → 1.175 |
| inspect | 431.08 → 465.08 | +7.9% | 377840 → 377840 | +0.0% | 4.120 → 4.262 | 0.97× | 0.793 → 0.721 |
| fib | 490.16 → 506.27 | +3.3% | 377840 → 377840 | +0.0% | 5.884 → 5.927 | 0.99× | 0.344 → 0.656 |
| map | 493.94 → 504.15 | +2.1% | 378256 → 378256 | +0.0% | 3.834 → 3.813 | 1.01× | 0.785 → 0.778 |
| strings | 447.53 → 439.49 | -1.8% | 377856 → 377856 | +0.0% | 14.778 → 14.540 | 1.02× | 0.812 → 0.564 |
| utf8 | 435.90 → 429.45 | -1.5% | 394896 → 394896 | +0.0% | 27.232 → 30.095 | 0.90× | 2.582 → 3.607 |
| laps | 583.39 → 584.62 | +0.2% | 378144 → 378144 | +0.0% | 16.026 → 15.935 | 1.01× | 2.469 → 2.647 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

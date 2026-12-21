# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T02:22:42+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 663.86 → 625.35 | -5.8% | 377840 → 377840 | +0.0% | 10.432 → 9.760 | 1.07× | 1.884 → 1.509 |
| primes | 562.26 → 522.84 | -7.0% | 377840 → 377840 | +0.0% | 46.150 → 44.654 | 1.03× | 6.369 → 4.911 |
| gc | 564.99 → 560.25 | -0.8% | 377840 → 377840 | +0.0% | 15.292 → 14.411 | 1.06× | 2.301 → 2.476 |
| list | 570.33 → 576.36 | +1.1% | 377840 → 377840 | +0.0% | 5.438 → 5.479 | 0.99× | 1.421 → 1.536 |
| inspect | 557.06 → 580.18 | +4.2% | 377840 → 377840 | +0.0% | 5.333 → 5.187 | 1.03× | 1.251 → 0.848 |
| fib | 565.93 → 578.38 | +2.2% | 377840 → 377840 | +0.0% | 7.512 → 7.519 | 1.00× | 1.231 → 1.602 |
| map | 575.54 → 554.71 | -3.6% | 378256 → 378256 | +0.0% | 4.254 → 4.044 | 1.05× | 0.474 → 0.224 |
| strings | 575.34 → 600.90 | +4.4% | 377856 → 377856 | +0.0% | 18.433 → 17.974 | 1.03× | 2.431 → 2.521 |
| utf8 | 541.68 → 540.20 | -0.3% | 394896 → 394896 | +0.0% | 25.566 → 26.765 | 0.96× | 4.211 → 2.834 |
| laps | 572.02 → 589.57 | +3.1% | 378144 → 378144 | +0.0% | 12.566 → 12.733 | 0.99× | 1.196 → 1.381 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T18:17:38+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 483.36 → 497.26 | +2.9% | 377600 → 377600 | +0.0% | 19.706 → 10.550 | 1.87× | 3.106 → 2.295 |
| fib | 621.81 → 659.04 | +6.0% | 377600 → 377600 | +0.0% | 9.511 → 8.748 | 1.09× | 2.460 → 2.016 |
| primes | 510.46 → 550.45 | +7.8% | 377600 → 377600 | +0.0% | 41.846 → 41.007 | 1.02× | 4.542 → 3.773 |
| laps | 626.54 → 571.32 | -8.8% | 377680 → 377680 | +0.0% | 21.783 → 20.370 | 1.07× | 3.969 → 2.511 |
| utf8 | 623.37 → 592.19 | -5.0% | 394656 → 394656 | +0.0% | 34.049 → 33.719 | 1.01× | 3.219 → 1.616 |
| list | 705.33 → 730.88 | +3.6% | 377600 → 377600 | +0.0% | 4.673 → 4.772 | 0.98× | 1.000 → 0.572 |
| map | 673.31 → 695.20 | +3.3% | 378016 → 378016 | +0.0% | 4.548 → 5.207 | 0.87× | 0.968 → 0.736 |
| strings | 704.14 → 733.72 | +4.2% | 377600 → 377600 | +0.0% | 22.027 → 21.006 | 1.05× | 2.070 → 2.594 |
| gc | 719.46 → 745.32 | +3.6% | 377600 → 377600 | +0.0% | 17.796 → 17.651 | 1.01× | 1.398 → 2.654 |
| inspect | 741.55 → 686.06 | -7.5% | 377600 → 377600 | +0.0% | 4.406 → 4.909 | 0.90× | 0.571 → 0.984 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

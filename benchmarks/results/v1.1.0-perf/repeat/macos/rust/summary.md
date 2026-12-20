# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:58:17+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 489.31 → 558.12 | +14.1% | 377600 → 377600 | +0.0% | 10.689 → 9.997 | 1.07× | 1.690 → 1.621 |
| fib | 571.46 → 545.61 | -4.5% | 377600 → 377600 | +0.0% | 5.709 → 5.724 | 1.00× | 0.406 → 0.311 |
| primes | 550.72 → 548.54 | -0.4% | 377600 → 377600 | +0.0% | 48.436 → 45.215 | 1.07× | 5.132 → 3.323 |
| laps | 614.21 → 607.16 | -1.1% | 377680 → 377680 | +0.0% | 22.542 → 22.153 | 1.02× | 1.854 → 1.636 |
| utf8 | 574.04 → 532.60 | -7.2% | 394656 → 394656 | +0.0% | 27.634 → 27.811 | 0.99× | 2.520 → 2.086 |
| list | 536.45 → 564.52 | +5.2% | 377600 → 377600 | +0.0% | 4.026 → 4.215 | 0.96× | 0.382 → 0.493 |
| map | 605.05 → 611.43 | +1.1% | 378016 → 378016 | +0.0% | 3.905 → 3.910 | 1.00× | 0.317 → 0.271 |
| strings | 564.27 → 622.83 | +10.4% | 377600 → 377600 | +0.0% | 20.022 → 19.725 | 1.02× | 2.074 → 1.751 |
| gc | 501.80 → 510.14 | +1.7% | 377600 → 377600 | +0.0% | 11.795 → 11.311 | 1.04× | 1.038 → 0.986 |
| inspect | 537.08 → 503.88 | -6.2% | 377600 → 377600 | +0.0% | 3.766 → 3.812 | 0.99× | 0.207 → 0.399 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

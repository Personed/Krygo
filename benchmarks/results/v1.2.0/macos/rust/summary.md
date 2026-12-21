# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T02:25:51+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 504.83 → 513.31 | +1.7% | 377840 → 377840 | +0.0% | 10.141 → 10.732 | 0.94× | 1.295 → 1.812 |
| fib | 597.32 → 573.26 | -4.0% | 377840 → 377840 | +0.0% | 8.933 → 8.427 | 1.06× | 1.866 → 1.307 |
| primes | 627.91 → 654.25 | +4.2% | 377840 → 377840 | +0.0% | 52.537 → 47.514 | 1.11× | 4.525 → 5.477 |
| laps | 528.22 → 553.63 | +4.8% | 378144 → 378144 | +0.0% | 13.285 → 14.146 | 0.94× | 0.770 → 1.139 |
| utf8 | 441.55 → 427.43 | -3.2% | 394896 → 394896 | +0.0% | 23.938 → 24.479 | 0.98× | 1.876 → 1.093 |
| list | 402.97 → 432.93 | +7.4% | 377840 → 377840 | +0.0% | 3.513 → 3.454 | 1.02× | 0.484 → 0.244 |
| map | 473.63 → 528.87 | +11.7% | 378256 → 378256 | +0.0% | 3.549 → 3.556 | 1.00× | 0.394 → 0.498 |
| strings | 470.99 → 459.60 | -2.4% | 377856 → 377856 | +0.0% | 16.160 → 16.109 | 1.00× | 0.586 → 0.699 |
| gc | 373.10 → 370.25 | -0.8% | 377840 → 377840 | +0.0% | 9.388 → 9.704 | 0.97× | 0.690 → 0.606 |
| inspect | 429.53 → 417.37 | -2.8% | 377840 → 377840 | +0.0% | 2.630 → 2.543 | 1.03× | 0.401 → 0.287 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

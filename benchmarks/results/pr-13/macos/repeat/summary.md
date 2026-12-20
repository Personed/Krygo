# Default Rust backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T17:35:55+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 457.17 → 368.74 | -19.3% | 377568 → 377600 | +0.0% | 12.920 → 15.661 | 0.82× | 0.514 → 1.488 |
| primes | 483.65 → 454.44 | -6.0% | 377568 → 377600 | +0.0% | 44.431 → 37.653 | 1.18× | 2.869 → 3.197 |
| gc | 629.87 → 576.33 | -8.5% | 377584 → 377600 | +0.0% | 17.119 → 12.427 | 1.38× | 2.030 → 1.815 |
| list | 662.65 → 629.15 | -5.1% | 377584 → 377600 | +0.0% | 4.274 → 4.205 | 1.02× | 0.630 → 0.650 |
| inspect | 443.90 → 371.46 | -16.3% | 377584 → 377600 | +0.0% | 2.321 → 2.436 | 0.95× | 0.253 → 0.343 |
| fib | 447.12 → 381.54 | -14.7% | 377584 → 377600 | +0.0% | 5.622 → 5.706 | 0.99× | 0.661 → 0.423 |
| map | 525.43 → 494.48 | -5.9% | 377968 → 378016 | +0.0% | 4.095 → 3.677 | 1.11× | 0.464 → 0.470 |
| strings | 587.31 → 533.38 | -9.2% | 377584 → 377600 | +0.0% | 20.032 → 15.433 | 1.30× | 1.322 → 0.790 |
| utf8 | 534.02 → 438.21 | -17.9% | 394624 → 394656 | +0.0% | 41.029 → 27.832 | 1.47× | 4.716 → 2.984 |
| laps | 518.53 → 475.88 | -8.2% | 377680 → 377680 | +0.0% | 23.918 → 16.349 | 1.46× | 1.317 → 1.156 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

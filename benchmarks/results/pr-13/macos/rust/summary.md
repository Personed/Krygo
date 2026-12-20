# Default Rust backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T17:38:14+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 460.61 → 427.79 | -7.1% | 377568 → 377600 | +0.0% | 12.390 → 13.793 | 0.90× | 0.374 → 0.361 |
| fib | 528.66 → 457.29 | -13.5% | 377584 → 377600 | +0.0% | 6.689 → 6.544 | 1.02× | 0.167 → 0.135 |
| primes | 460.02 → 438.96 | -4.6% | 377568 → 377600 | +0.0% | 38.316 → 32.218 | 1.19× | 0.573 → 0.416 |
| laps | 639.86 → 562.22 | -12.1% | 377680 → 377680 | +0.0% | 25.219 → 17.899 | 1.41× | 1.041 → 1.044 |
| utf8 | 591.58 → 470.85 | -20.4% | 394624 → 394656 | +0.0% | 27.509 → 19.173 | 1.43× | 0.297 → 0.539 |
| list | 484.65 → 468.45 | -3.3% | 377584 → 377600 | +0.0% | 4.304 → 4.603 | 0.94× | 0.554 → 0.927 |
| map | 687.71 → 653.57 | -5.0% | 377968 → 378016 | +0.0% | 6.165 → 5.480 | 1.13× | 0.995 → 0.724 |
| strings | 743.90 → 684.95 | -7.9% | 377584 → 377600 | +0.0% | 27.030 → 19.071 | 1.42× | 1.126 → 2.482 |
| gc | 823.66 → 654.96 | -20.5% | 377584 → 377600 | +0.0% | 17.570 → 10.828 | 1.62× | 2.419 → 0.724 |
| inspect | 561.78 → 562.67 | +0.2% | 377584 → 377600 | +0.0% | 4.169 → 4.036 | 1.03× | 0.531 → 0.557 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

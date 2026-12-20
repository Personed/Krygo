# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T20:59:20+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 478.01 → 512.80 | +7.3% | 377600 → 377600 | +0.0% | 9.223 → 9.176 | 1.01× | 2.160 → 1.531 |
| primes | 442.38 → 460.04 | +4.0% | 377600 → 377600 | +0.0% | 39.900 → 37.815 | 1.06× | 5.925 → 4.389 |
| gc | 586.17 → 622.74 | +6.2% | 377600 → 377600 | +0.0% | 13.448 → 13.612 | 0.99× | 1.715 → 2.275 |
| list | 471.25 → 589.23 | +25.0% | 377600 → 377600 | +0.0% | 3.039 → 3.005 | 1.01× | 0.267 → 0.285 |
| inspect | 449.04 → 473.82 | +5.5% | 377600 → 377600 | +0.0% | 3.162 → 3.230 | 0.98× | 0.277 → 0.270 |
| fib | 470.07 → 582.26 | +23.9% | 377600 → 377600 | +0.0% | 5.905 → 5.988 | 0.99× | 0.785 → 0.936 |
| map | 451.12 → 428.41 | -5.0% | 378016 → 378016 | +0.0% | 2.601 → 2.619 | 0.99× | 0.158 → 0.137 |
| strings | 497.78 → 456.58 | -8.3% | 377600 → 377600 | +0.0% | 16.387 → 16.181 | 1.01× | 1.752 → 1.810 |
| utf8 | 359.01 → 359.01 | -0.0% | 394656 → 394656 | +0.0% | 20.223 → 20.328 | 0.99× | 1.111 → 2.129 |
| laps | 519.90 → 511.14 | -1.7% | 377680 → 377680 | +0.0% | 17.691 → 17.833 | 0.99× | 1.632 → 1.487 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

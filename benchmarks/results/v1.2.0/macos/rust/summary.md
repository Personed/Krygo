# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T01:13:45+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 633.31 → 453.14 | -28.4% | 377840 → 378048 | +0.1% | 10.010 → 10.039 | 1.00× | 3.183 → 2.813 |
| fib | 526.66 → 625.11 | +18.7% | 377840 → 378048 | +0.1% | 6.348 → 7.812 | 0.81× | 1.260 → 1.543 |
| primes | 561.34 → 575.91 | +2.6% | 377840 → 378048 | +0.1% | 41.472 → 48.113 | 0.86× | 5.547 → 9.476 |
| laps | 789.94 → 786.88 | -0.4% | 378144 → 378144 | +0.0% | 18.872 → 18.366 | 1.03× | 2.418 → 2.382 |
| utf8 | 614.79 → 544.31 | -11.5% | 394896 → 395104 | +0.1% | 24.594 → 24.672 | 1.00× | 2.613 → 1.605 |
| list | 440.75 → 476.17 | +8.0% | 377840 → 378048 | +0.1% | 3.861 → 3.742 | 1.03× | 0.456 → 0.382 |
| map | 500.93 → 508.79 | +1.6% | 378256 → 378480 | +0.1% | 3.892 → 3.667 | 1.06× | 0.439 → 0.393 |
| strings | 660.91 → 516.53 | -21.8% | 377856 → 378064 | +0.1% | 18.600 → 18.511 | 1.00× | 3.238 → 2.919 |
| gc | 456.33 → 479.44 | +5.1% | 377840 → 378064 | +0.1% | 12.080 → 11.938 | 1.01× | 0.454 → 0.336 |
| inspect | 415.80 → 412.38 | -0.8% | 377840 → 378048 | +0.1% | 3.719 → 3.591 | 1.04× | 1.003 → 0.939 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

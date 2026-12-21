# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T00:39:56+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 395.89 → 416.21 | +5.1% | 377840 → 378048 | +0.1% | 9.241 → 8.104 | 1.14× | 1.413 → 1.386 |
| fib | 550.34 → 564.28 | +2.5% | 377840 → 378048 | +0.1% | 7.065 → 7.767 | 0.91× | 1.741 → 2.521 |
| primes | 623.94 → 642.90 | +3.0% | 377840 → 378048 | +0.1% | 39.675 → 37.125 | 1.07× | 7.507 → 4.773 |
| laps | 908.78 → 789.03 | -13.2% | 378144 → 378144 | +0.0% | 15.412 → 17.695 | 0.87× | 1.347 → 2.386 |
| utf8 | 426.62 → 399.62 | -6.3% | 394896 → 395104 | +0.1% | 23.751 → 25.178 | 0.94× | 0.573 → 0.610 |
| list | 506.48 → 498.08 | -1.7% | 377840 → 378048 | +0.1% | 3.516 → 3.501 | 1.00× | 0.330 → 0.524 |
| map | 638.41 → 628.00 | -1.6% | 378256 → 378480 | +0.1% | 7.240 → 6.949 | 1.04× | 0.658 → 1.673 |
| strings | 713.26 → 781.97 | +9.6% | 377856 → 378064 | +0.1% | 25.011 → 23.001 | 1.09× | 3.786 → 2.680 |
| gc | 638.35 → 687.99 | +7.8% | 377840 → 378064 | +0.1% | 17.597 → 18.887 | 0.93× | 1.971 → 2.827 |
| inspect | 562.30 → 545.10 | -3.1% | 377840 → 378048 | +0.1% | 2.867 → 3.305 | 0.87× | 0.392 → 0.792 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T00:39:00+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 261.76 → 268.25 | +2.5% | 362088 → 363672 | +0.4% | 4.623 → 4.613 | 1.00× | 0.018 → 0.026 |
| fib | 276.40 → 282.82 | +2.3% | 365272 → 366888 | +0.4% | 1.836 → 1.857 | 0.99× | 0.014 → 0.013 |
| primes | 266.42 → 273.33 | +2.6% | 362352 → 363952 | +0.4% | 39.871 → 39.992 | 1.00× | 0.048 → 0.027 |
| laps | 296.70 → 306.12 | +3.2% | 368080 → 369104 | +0.3% | 6.123 → 6.152 | 1.00× | 0.035 → 0.029 |
| utf8 | 268.39 → 275.85 | +2.8% | 380736 → 382352 | +0.4% | 11.600 → 11.567 | 1.00× | 0.058 → 0.067 |
| list | 265.29 → 271.69 | +2.4% | 362240 → 363840 | +0.4% | 0.727 → 0.731 | 1.00× | 0.007 → 0.010 |
| map | 318.91 → 326.65 | +2.4% | 379432 → 381032 | +0.4% | 0.914 → 0.908 | 1.01× | 0.015 → 0.012 |
| strings | 294.86 → 301.38 | +2.2% | 368680 → 370312 | +0.4% | 6.469 → 6.501 | 1.00× | 0.018 → 0.031 |
| gc | 276.48 → 283.06 | +2.4% | 363952 → 365584 | +0.4% | 3.978 → 3.962 | 1.00× | 0.024 → 0.016 |
| inspect | 269.50 → 274.70 | +1.9% | 362064 → 363648 | +0.4% | 0.715 → 0.717 | 1.00× | 0.005 → 0.006 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T02:05:16+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 261.23 → 262.31 | +0.4% | 362088 → 362360 | +0.1% | 4.615 → 4.653 | 0.99× | 0.018 → 0.014 |
| primes | 264.90 → 267.62 | +1.0% | 362352 → 362624 | +0.1% | 39.847 → 39.784 | 1.00× | 0.037 → 0.025 |
| gc | 273.98 → 277.12 | +1.1% | 363952 → 364224 | +0.1% | 4.020 → 4.014 | 1.00× | 0.016 → 0.017 |
| list | 263.14 → 265.73 | +1.0% | 362240 → 362512 | +0.1% | 0.730 → 0.727 | 1.00× | 0.007 → 0.012 |
| inspect | 266.41 → 268.27 | +0.7% | 362048 → 362320 | +0.1% | 0.722 → 0.722 | 1.00× | 0.008 → 0.007 |
| fib | 273.32 → 276.20 | +1.1% | 365272 → 365544 | +0.1% | 1.833 → 1.787 | 1.03× | 0.012 → 0.019 |
| map | 317.20 → 319.26 | +0.7% | 379432 → 379720 | +0.1% | 0.907 → 0.906 | 1.00× | 0.007 → 0.010 |
| strings | 292.20 → 294.61 | +0.8% | 368680 → 368952 | +0.1% | 6.512 → 6.542 | 1.00× | 0.032 → 0.043 |
| utf8 | 267.09 → 270.28 | +1.2% | 380736 → 380992 | +0.1% | 11.372 → 11.466 | 0.99× | 0.064 → 0.075 |
| laps | 295.32 → 298.75 | +1.2% | 368080 → 368480 | +0.1% | 6.168 → 6.133 | 1.01× | 0.025 → 0.020 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

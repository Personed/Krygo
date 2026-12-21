# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T03:11:51+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 323.51 → 323.95 | +0.1% | 362088 → 362360 | +0.1% | 5.152 → 5.023 | 1.03× | 0.033 → 0.057 |
| fib | 335.93 → 342.20 | +1.9% | 365272 → 365544 | +0.1% | 2.350 → 2.270 | 1.04× | 0.019 → 0.011 |
| primes | 325.57 → 330.98 | +1.7% | 362352 → 362624 | +0.1% | 45.476 → 45.404 | 1.00× | 0.052 → 0.077 |
| laps | 363.53 → 368.81 | +1.5% | 368080 → 368480 | +0.1% | 7.832 → 7.930 | 0.99× | 0.046 → 0.036 |
| utf8 | 331.67 → 338.71 | +2.1% | 380736 → 380992 | +0.1% | 14.673 → 14.938 | 0.98× | 0.107 → 0.119 |
| list | 333.54 → 337.29 | +1.1% | 362240 → 362512 | +0.1% | 0.869 → 0.866 | 1.00× | 0.006 → 0.008 |
| map | 399.10 → 403.68 | +1.1% | 379432 → 379720 | +0.1% | 1.093 → 1.087 | 1.00× | 0.011 → 0.011 |
| strings | 360.01 → 365.29 | +1.5% | 368680 → 368952 | +0.1% | 8.878 → 8.383 | 1.06× | 0.050 → 0.030 |
| gc | 342.95 → 350.56 | +2.2% | 363952 → 364224 | +0.1% | 4.925 → 5.222 | 0.94× | 0.071 → 0.110 |
| inspect | 336.30 → 337.49 | +0.4% | 362064 → 362336 | +0.1% | 0.879 → 0.868 | 1.01× | 0.015 → 0.020 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

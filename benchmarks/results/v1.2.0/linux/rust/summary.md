# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T02:24:21+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 317.48 → 323.76 | +2.0% | 362088 → 362360 | +0.1% | 5.156 → 5.015 | 1.03× | 0.019 → 0.060 |
| fib | 336.92 → 341.47 | +1.4% | 365272 → 365544 | +0.1% | 2.341 → 2.266 | 1.03× | 0.023 → 0.020 |
| primes | 325.47 → 328.76 | +1.0% | 362352 → 362624 | +0.1% | 45.526 → 45.311 | 1.00× | 0.089 → 0.109 |
| laps | 366.31 → 369.12 | +0.8% | 368080 → 368480 | +0.1% | 7.783 → 7.881 | 0.99× | 0.029 → 0.028 |
| utf8 | 328.06 → 332.90 | +1.5% | 380736 → 380992 | +0.1% | 14.651 → 14.902 | 0.98× | 0.132 → 0.109 |
| list | 325.14 → 327.59 | +0.8% | 362240 → 362512 | +0.1% | 0.879 → 0.882 | 1.00× | 0.010 → 0.008 |
| map | 394.12 → 400.32 | +1.6% | 379432 → 379720 | +0.1% | 1.094 → 1.100 | 0.99× | 0.006 → 0.010 |
| strings | 359.94 → 364.82 | +1.4% | 368680 → 368952 | +0.1% | 8.890 → 8.372 | 1.06× | 0.026 → 0.016 |
| gc | 338.43 → 341.82 | +1.0% | 363952 → 364224 | +0.1% | 4.778 → 5.135 | 0.93× | 0.054 → 0.200 |
| inspect | 330.05 → 333.66 | +1.1% | 362064 → 362336 | +0.1% | 0.860 → 0.856 | 1.00× | 0.020 → 0.013 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

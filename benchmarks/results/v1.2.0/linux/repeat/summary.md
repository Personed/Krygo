# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T02:22:21+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 334.30 → 337.67 | +1.0% | 362088 → 362360 | +0.1% | 5.239 → 5.133 | 1.02× | 0.037 → 0.064 |
| primes | 340.02 → 343.60 | +1.1% | 362352 → 362624 | +0.1% | 45.504 → 45.425 | 1.00× | 0.067 → 0.054 |
| gc | 349.02 → 349.66 | +0.2% | 363952 → 364224 | +0.1% | 4.977 → 5.105 | 0.97× | 0.074 → 0.111 |
| list | 330.88 → 332.06 | +0.4% | 362240 → 362512 | +0.1% | 0.871 → 0.867 | 1.00× | 0.009 → 0.010 |
| inspect | 337.17 → 338.80 | +0.5% | 362048 → 362320 | +0.1% | 0.863 → 0.872 | 0.99× | 0.010 → 0.011 |
| fib | 347.71 → 350.17 | +0.7% | 365272 → 365544 | +0.1% | 2.354 → 2.282 | 1.03× | 0.025 → 0.021 |
| map | 400.60 → 407.25 | +1.7% | 379432 → 379720 | +0.1% | 1.095 → 1.096 | 1.00× | 0.018 → 0.018 |
| strings | 367.67 → 373.82 | +1.7% | 368680 → 368952 | +0.1% | 8.985 → 8.462 | 1.06× | 0.064 → 0.072 |
| utf8 | 341.71 → 344.59 | +0.8% | 380736 → 380992 | +0.1% | 14.754 → 15.000 | 0.98× | 0.105 → 0.057 |
| laps | 370.62 → 375.85 | +1.4% | 368080 → 368480 | +0.1% | 7.909 → 7.993 | 0.99× | 0.080 → 0.063 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

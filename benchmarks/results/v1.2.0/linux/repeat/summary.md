# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-21T03:09:22+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 253.70 → 256.83 | +1.2% | 362088 → 362360 | +0.1% | 4.268 → 4.256 | 1.00× | 0.009 → 0.010 |
| primes | 257.88 → 260.35 | +1.0% | 362352 → 362624 | +0.1% | 38.148 → 38.091 | 1.00× | 0.038 → 0.034 |
| gc | 266.50 → 269.56 | +1.1% | 363952 → 364224 | +0.1% | 3.609 → 3.596 | 1.00× | 0.029 → 0.027 |
| list | 257.32 → 258.94 | +0.6% | 362240 → 362512 | +0.1% | 0.581 → 0.582 | 1.00× | 0.011 → 0.017 |
| inspect | 260.54 → 262.80 | +0.9% | 362048 → 362320 | +0.1% | 0.589 → 0.587 | 1.00× | 0.018 → 0.016 |
| fib | 267.14 → 269.23 | +0.8% | 365272 → 365544 | +0.1% | 1.920 → 1.885 | 1.02× | 0.011 → 0.017 |
| map | 284.51 → 287.22 | +1.0% | 379432 → 379720 | +0.1% | 0.758 → 0.748 | 1.01× | 0.010 → 0.015 |
| strings | 289.93 → 293.08 | +1.1% | 368680 → 368952 | +0.1% | 5.905 → 5.896 | 1.00× | 0.033 → 0.033 |
| utf8 | 265.60 → 270.09 | +1.7% | 380736 → 380992 | +0.1% | 11.046 → 11.148 | 0.99× | 0.053 → 0.042 |
| laps | 295.35 → 298.61 | +1.1% | 368080 → 368480 | +0.1% | 6.186 → 6.201 | 1.00× | 0.031 → 0.037 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-21T02:07:06+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 251.24 → 253.34 | +0.8% | 362088 → 362360 | +0.1% | 4.260 → 4.258 | 1.00× | 0.018 → 0.014 |
| fib | 265.35 → 268.39 | +1.1% | 365272 → 365544 | +0.1% | 1.910 → 1.869 | 1.02× | 0.008 → 0.011 |
| primes | 257.46 → 259.12 | +0.6% | 362352 → 362624 | +0.1% | 38.189 → 38.178 | 1.00× | 0.037 → 0.053 |
| laps | 290.29 → 292.69 | +0.8% | 368080 → 368480 | +0.1% | 6.137 → 6.152 | 1.00× | 0.032 → 0.022 |
| utf8 | 259.80 → 263.84 | +1.6% | 380736 → 380992 | +0.1% | 10.931 → 11.017 | 0.99× | 0.042 → 0.054 |
| list | 255.31 → 258.73 | +1.3% | 362240 → 362512 | +0.1% | 0.587 → 0.592 | 0.99× | 0.013 → 0.014 |
| map | 287.94 → 285.21 | -0.9% | 379432 → 379720 | +0.1% | 0.769 → 0.770 | 1.00× | 0.008 → 0.008 |
| strings | 287.32 → 290.36 | +1.1% | 368680 → 368952 | +0.1% | 5.920 → 5.905 | 1.00× | 0.020 → 0.017 |
| gc | 271.05 → 273.47 | +0.9% | 363952 → 364224 | +0.1% | 3.636 → 3.618 | 1.01× | 0.018 → 0.028 |
| inspect | 262.59 → 266.88 | +1.6% | 362064 → 362336 | +0.1% | 0.593 → 0.592 | 1.00× | 0.011 → 0.012 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

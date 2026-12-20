# Default Rust backend comparison

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T16:33:53+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 414.36 → 377.61 | -8.9% | 362168 → 362208 | +0.0% | 12.948 → 12.954 | 1.00× | 0.043 → 0.057 |
| fib | 423.88 → 390.31 | -7.9% | 362632 → 363200 | +0.2% | 3.686 → 3.046 | 1.21× | 0.016 → 0.008 |
| primes | 422.30 → 388.29 | -8.1% | 362184 → 362192 | +0.0% | 66.645 → 66.451 | 1.00× | 0.061 → 0.079 |
| laps | 475.66 → 434.55 | -8.6% | 368768 → 368504 | -0.1% | 19.671 → 15.763 | 1.25× | 0.096 → 0.085 |
| utf8 | 477.29 → 435.58 | -8.7% | 383488 → 383144 | -0.1% | 24.304 → 20.265 | 1.20× | 0.221 → 0.072 |
| list | 429.55 → 391.02 | -9.0% | 362664 → 362512 | -0.0% | 0.915 → 0.900 | 1.02× | 0.014 → 0.014 |
| map | 517.83 → 458.11 | -11.5% | 378440 → 377648 | -0.2% | 1.352 → 1.323 | 1.02× | 0.020 → 0.019 |
| strings | 470.83 → 433.57 | -7.9% | 368088 → 367584 | -0.1% | 13.061 → 9.196 | 1.42× | 0.059 → 0.049 |
| gc | 457.57 → 406.38 | -11.2% | 364328 → 363712 | -0.2% | 12.544 → 6.256 | 2.00× | 0.046 → 0.024 |
| inspect | 419.16 → 378.00 | -9.8% | 362392 → 362192 | -0.1% | 0.862 → 0.842 | 1.02× | 0.009 → 0.010 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

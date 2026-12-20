# Default Rust backend comparison

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

Intel(R) Xeon(R) 6973P-C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T08:10:43+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 381.14 → 320.21 | -16.0% | 373064 → 362168 | -2.9% | 15.056 → 11.280 | 1.33× | 0.033 → 0.019 |
| fib | 380.65 → 326.10 | -14.3% | 373016 → 362632 | -2.8% | 6.199 → 2.656 | 2.33× | 0.013 → 0.011 |
| primes | 384.34 → 323.23 | -15.9% | 373048 → 362184 | -2.9% | 51.854 → 51.448 | 1.01× | 0.059 → 0.079 |
| laps | 453.03 → 397.63 | -12.2% | 381648 → 368768 | -3.4% | 12.540 → 12.496 | 1.00× | 0.032 → 0.025 |
| utf8 | 438.72 → 374.09 | -14.7% | 396368 → 383488 | -3.2% | 19.073 → 15.825 | 1.21× | 0.150 → 0.037 |
| list | 392.90 → 330.88 | -15.8% | 373688 → 362664 | -3.0% | 0.575 → 0.573 | 1.00× | 0.018 → 0.010 |
| map | 482.30 → 374.62 | -22.3% | 390832 → 378440 | -3.2% | 1.975 → 1.275 | 1.55× | 0.091 → 0.055 |
| strings | 468.62 → 377.27 | -19.5% | 380920 → 368088 | -3.4% | 10.557 → 7.480 | 1.41× | 0.082 → 0.072 |
| gc | 419.40 → 353.15 | -15.8% | 376344 → 364328 | -3.2% | 10.144 → 7.343 | 1.38× | 0.034 → 0.035 |
| inspect | 388.43 → 328.40 | -15.5% | 373352 → 362392 | -2.9% | 0.557 → 0.560 | 0.99× | 0.017 → 0.027 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

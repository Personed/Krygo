# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T00:37:07+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 313.45 → 320.70 | +2.3% | 362088 → 363672 | +0.4% | 5.137 → 5.119 | 1.00× | 0.023 → 0.017 |
| primes | 318.30 → 327.11 | +2.8% | 362352 → 363952 | +0.4% | 45.339 → 45.457 | 1.00× | 0.085 → 0.043 |
| gc | 329.90 → 340.08 | +3.1% | 363952 → 365584 | +0.4% | 4.888 → 5.001 | 0.98× | 0.094 → 0.164 |
| list | 315.76 → 323.86 | +2.6% | 362240 → 363840 | +0.4% | 0.849 → 0.845 | 1.01× | 0.017 → 0.013 |
| inspect | 320.27 → 329.83 | +3.0% | 362048 → 363648 | +0.4% | 0.851 → 0.845 | 1.01× | 0.014 → 0.014 |
| fib | 329.77 → 339.52 | +3.0% | 365272 → 366888 | +0.4% | 2.317 → 2.261 | 1.02× | 0.012 → 0.019 |
| map | 383.90 → 392.36 | +2.2% | 379432 → 381032 | +0.4% | 1.066 → 1.057 | 1.01× | 0.012 → 0.012 |
| strings | 353.46 → 362.07 | +2.4% | 368680 → 370312 | +0.4% | 8.859 → 8.385 | 1.06× | 0.057 → 0.044 |
| utf8 | 323.05 → 329.71 | +2.1% | 380736 → 382352 | +0.4% | 14.691 → 15.159 | 0.97× | 0.095 → 0.055 |
| laps | 356.61 → 366.81 | +2.9% | 368080 → 369104 | +0.3% | 7.889 → 7.569 | 1.04× | 0.057 → 0.064 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

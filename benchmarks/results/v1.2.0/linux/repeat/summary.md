# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T01:10:14+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 219.10 → 222.85 | +1.7% | 362088 → 363672 | +0.4% | 3.656 → 3.663 | 1.00× | 0.014 → 0.013 |
| primes | 222.51 → 226.81 | +1.9% | 362352 → 363952 | +0.4% | 33.060 → 33.277 | 0.99× | 0.049 → 0.054 |
| gc | 230.66 → 235.26 | +2.0% | 363952 → 365584 | +0.4% | 3.134 → 3.140 | 1.00× | 0.065 → 0.071 |
| list | 221.44 → 226.10 | +2.1% | 362240 → 363840 | +0.4% | 0.642 → 0.644 | 1.00× | 0.009 → 0.008 |
| inspect | 223.88 → 228.67 | +2.1% | 362048 → 363648 | +0.4% | 0.639 → 0.641 | 1.00× | 0.010 → 0.010 |
| fib | 228.32 → 232.96 | +2.0% | 365272 → 366888 | +0.4% | 1.336 → 1.419 | 0.94× | 0.014 → 0.013 |
| map | 261.34 → 266.80 | +2.1% | 379432 → 381032 | +0.4% | 0.795 → 0.786 | 1.01× | 0.008 → 0.007 |
| strings | 243.51 → 251.07 | +3.1% | 368680 → 370312 | +0.4% | 4.462 → 4.463 | 1.00× | 0.017 → 0.017 |
| utf8 | 224.88 → 228.88 | +1.8% | 380736 → 382352 | +0.4% | 7.832 → 8.832 | 0.89× | 0.044 → 0.083 |
| laps | 246.18 → 253.18 | +2.8% | 368080 → 369104 | +0.3% | 5.283 → 5.313 | 0.99× | 0.020 → 0.017 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

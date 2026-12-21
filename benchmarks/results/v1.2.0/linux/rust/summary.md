# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T01:12:19+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 271.35 → 277.03 | +2.1% | 362088 → 363672 | +0.4% | 4.643 → 4.653 | 1.00× | 0.026 → 0.041 |
| fib | 285.83 → 293.93 | +2.8% | 365272 → 366888 | +0.4% | 1.862 → 1.882 | 0.99× | 0.012 → 0.019 |
| primes | 272.28 → 281.65 | +3.4% | 362352 → 363952 | +0.4% | 39.974 → 40.085 | 1.00× | 0.037 → 0.038 |
| laps | 306.12 → 314.05 | +2.6% | 368080 → 369104 | +0.3% | 6.216 → 6.219 | 1.00× | 0.025 → 0.031 |
| utf8 | 283.14 → 286.93 | +1.3% | 380736 → 382352 | +0.4% | 11.425 → 11.670 | 0.98× | 0.072 → 0.071 |
| list | 273.03 → 279.94 | +2.5% | 362240 → 363840 | +0.4% | 0.739 → 0.734 | 1.01× | 0.010 → 0.003 |
| map | 326.25 → 335.96 | +3.0% | 379432 → 381032 | +0.4% | 0.923 → 0.917 | 1.01× | 0.008 → 0.007 |
| strings | 302.47 → 310.03 | +2.5% | 368680 → 370312 | +0.4% | 6.571 → 6.594 | 1.00× | 0.012 → 0.021 |
| gc | 285.43 → 294.02 | +3.0% | 363952 → 365584 | +0.4% | 4.060 → 4.034 | 1.01× | 0.017 → 0.018 |
| inspect | 276.35 → 284.27 | +2.9% | 362064 → 363648 | +0.4% | 0.710 → 0.713 | 1.00× | 0.018 → 0.021 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

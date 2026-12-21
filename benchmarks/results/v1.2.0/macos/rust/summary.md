# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T02:08:36+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 486.73 → 524.47 | +7.8% | 377840 → 377840 | +0.0% | 7.474 → 8.119 | 0.92× | 0.767 → 1.370 |
| fib | 569.45 → 576.36 | +1.2% | 377840 → 377840 | +0.0% | 6.226 → 6.664 | 0.93× | 0.775 → 0.685 |
| primes | 508.32 → 475.04 | -6.5% | 377840 → 377840 | +0.0% | 41.232 → 41.436 | 1.00× | 4.787 → 4.867 |
| laps | 650.03 → 693.80 | +6.7% | 378144 → 378144 | +0.0% | 14.383 → 14.012 | 1.03× | 1.135 → 0.777 |
| utf8 | 554.36 → 556.06 | +0.3% | 394896 → 394896 | +0.0% | 22.573 → 21.942 | 1.03× | 2.246 → 2.884 |
| list | 427.02 → 423.95 | -0.7% | 377840 → 377840 | +0.0% | 2.934 → 3.031 | 0.97× | 0.296 → 0.153 |
| map | 444.39 → 429.34 | -3.4% | 378256 → 378256 | +0.0% | 3.059 → 3.189 | 0.96× | 0.330 → 0.431 |
| strings | 422.02 → 446.43 | +5.8% | 377856 → 377856 | +0.0% | 15.534 → 16.008 | 0.97× | 1.064 → 1.538 |
| gc | 340.63 → 348.63 | +2.3% | 377840 → 377840 | +0.0% | 7.743 → 7.782 | 1.00× | 0.265 → 0.333 |
| inspect | 381.57 → 385.06 | +0.9% | 377840 → 377840 | +0.0% | 2.528 → 2.571 | 0.98× | 0.203 → 0.333 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

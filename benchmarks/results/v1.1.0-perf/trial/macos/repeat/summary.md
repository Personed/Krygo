# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T22:00:58+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 331.38 → 337.45 | +1.8% | 377600 → 377600 | +0.0% | 5.364 → 5.352 | 1.00× | 0.063 → 0.106 |
| primes | 321.78 → 326.45 | +1.5% | 377600 → 377600 | +0.0% | 32.821 → 32.078 | 1.02× | 2.018 → 1.973 |
| gc | 350.45 → 347.48 | -0.8% | 377600 → 377600 | +0.0% | 11.068 → 11.055 | 1.00× | 0.237 → 0.207 |
| list | 345.00 → 342.96 | -0.6% | 377600 → 377600 | +0.0% | 2.110 → 2.143 | 0.98× | 0.066 → 0.077 |
| inspect | 361.97 → 338.13 | -6.6% | 377600 → 377600 | +0.0% | 2.414 → 2.541 | 0.95× | 0.382 → 0.518 |
| fib | 341.47 → 352.59 | +3.3% | 377600 → 377600 | +0.0% | 4.181 → 4.050 | 1.03× | 0.467 → 0.368 |
| map | 423.96 → 408.89 | -3.6% | 378016 → 378016 | +0.0% | 2.263 → 2.253 | 1.00× | 0.078 → 0.098 |
| strings | 383.41 → 376.05 | -1.9% | 377600 → 377600 | +0.0% | 16.176 → 16.076 | 1.01× | 0.606 → 0.753 |
| utf8 | 357.73 → 337.67 | -5.6% | 394656 → 394656 | +0.0% | 17.235 → 17.686 | 0.97× | 0.810 → 0.502 |
| laps | 397.64 → 384.79 | -3.2% | 377680 → 377680 | +0.0% | 14.284 → 14.865 | 0.96× | 0.657 → 1.336 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

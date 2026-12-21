# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T00:37:48+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 435.74 → 444.88 | +2.1% | 377840 → 378048 | +0.1% | 9.562 → 9.716 | 0.98× | 1.457 → 1.405 |
| primes | 457.84 → 490.98 | +7.2% | 377840 → 378048 | +0.1% | 44.109 → 44.909 | 0.98× | 3.810 → 6.106 |
| gc | 492.21 → 480.24 | -2.4% | 377840 → 378064 | +0.1% | 11.696 → 12.032 | 0.97× | 2.180 → 2.062 |
| list | 440.21 → 484.60 | +10.1% | 377840 → 378048 | +0.1% | 3.152 → 3.111 | 1.01× | 0.361 → 0.245 |
| inspect | 454.69 → 527.26 | +16.0% | 377840 → 378048 | +0.1% | 2.994 → 3.027 | 0.99× | 0.284 → 0.278 |
| fib | 437.05 → 469.43 | +7.4% | 377840 → 378048 | +0.1% | 6.145 → 6.442 | 0.95× | 0.940 → 1.228 |
| map | 461.65 → 465.36 | +0.8% | 378256 → 378480 | +0.1% | 5.827 → 5.930 | 0.98× | 0.594 → 0.847 |
| strings | 496.42 → 491.75 | -0.9% | 377856 → 378064 | +0.1% | 14.993 → 14.939 | 1.00× | 0.549 → 0.820 |
| utf8 | 439.35 → 472.86 | +7.6% | 394896 → 395104 | +0.1% | 23.818 → 22.239 | 1.07× | 2.917 → 2.506 |
| laps | 488.84 → 530.08 | +8.4% | 378144 → 378144 | +0.0% | 10.822 → 10.893 | 0.99× | 0.411 → 0.606 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

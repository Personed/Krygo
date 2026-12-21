# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T03:11:48+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 559.91 → 567.35 | +1.3% | 377840 → 377840 | +0.0% | 11.143 → 11.119 | 1.00× | 1.158 → 1.627 |
| primes | 625.21 → 657.29 | +5.1% | 377840 → 377840 | +0.0% | 49.614 → 49.188 | 1.01× | 4.950 → 4.171 |
| gc | 566.05 → 567.34 | +0.2% | 377840 → 377840 | +0.0% | 13.738 → 13.112 | 1.05× | 2.619 → 1.382 |
| list | 394.65 → 414.52 | +5.0% | 377840 → 377840 | +0.0% | 2.912 → 3.040 | 0.96× | 0.400 → 0.577 |
| inspect | 479.69 → 490.41 | +2.2% | 377840 → 377840 | +0.0% | 4.575 → 4.453 | 1.03× | 1.669 → 1.434 |
| fib | 466.47 → 442.09 | -5.2% | 377840 → 377840 | +0.0% | 4.389 → 4.184 | 1.05× | 0.663 → 0.514 |
| map | 629.72 → 626.72 | -0.5% | 378256 → 378256 | +0.0% | 2.624 → 2.526 | 1.04× | 0.173 → 0.119 |
| strings | 480.06 → 486.95 | +1.4% | 377856 → 377856 | +0.0% | 18.159 → 19.304 | 0.94× | 2.404 → 2.813 |
| utf8 | 518.52 → 544.68 | +5.0% | 394896 → 394896 | +0.0% | 26.827 → 26.873 | 1.00× | 4.032 → 4.244 |
| laps | 769.74 → 753.93 | -2.1% | 378144 → 378144 | +0.0% | 16.872 → 16.139 | 1.05× | 3.281 → 2.772 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

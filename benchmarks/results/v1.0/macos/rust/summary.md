# Default Rust backend comparison

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T08:11:37+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 491.63 → 420.36 | -14.5% | 377904 → 377568 | -0.1% | 15.413 → 10.496 | 1.47× | 0.186 → 0.170 |
| fib | 447.19 → 432.80 | -3.2% | 377904 → 377584 | -0.1% | 8.797 → 5.090 | 1.73× | 0.327 → 0.246 |
| primes | 449.01 → 383.52 | -14.6% | 377904 → 377568 | -0.1% | 38.219 → 37.879 | 1.01× | 1.750 → 2.190 |
| laps | 516.96 → 430.54 | -16.7% | 394512 → 377680 | -4.3% | 29.791 → 29.712 | 1.00× | 2.039 → 0.965 |
| utf8 | 580.10 → 465.10 | -19.8% | 411488 → 394640 | -4.1% | 46.855 → 37.362 | 1.25× | 1.191 → 0.604 |
| list | 544.15 → 469.80 | -13.7% | 377904 → 377568 | -0.1% | 2.336 → 2.248 | 1.04× | 0.151 → 0.128 |
| map | 591.06 → 517.22 | -12.5% | 394816 → 377968 | -4.3% | 3.950 → 3.376 | 1.17× | 0.472 → 0.490 |
| strings | 706.69 → 597.71 | -15.4% | 394432 → 377584 | -4.3% | 40.379 → 30.961 | 1.30× | 2.282 → 3.133 |
| gc | 674.33 → 648.90 | -3.8% | 394432 → 377584 | -4.3% | 36.107 → 25.849 | 1.40× | 1.149 → 1.248 |
| inspect | 556.48 → 445.83 | -19.9% | 377904 → 377568 | -0.1% | 2.163 → 2.127 | 1.02× | 0.055 → 0.062 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

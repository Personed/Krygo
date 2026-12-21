# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T01:12:59+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 564.92 → 541.41 | -4.2% | 377840 → 378048 | +0.1% | 9.969 → 9.159 | 1.09× | 1.902 → 1.441 |
| primes | 575.41 → 565.25 | -1.8% | 377840 → 378048 | +0.1% | 53.422 → 56.397 | 0.95× | 11.348 → 13.004 |
| gc | 784.73 → 743.30 | -5.3% | 377840 → 378064 | +0.1% | 15.242 → 16.545 | 0.92× | 2.072 → 1.892 |
| list | 673.80 → 745.33 | +10.6% | 377840 → 378048 | +0.1% | 4.189 → 4.634 | 0.90× | 0.481 → 0.704 |
| inspect | 627.53 → 612.31 | -2.4% | 377840 → 378048 | +0.1% | 5.963 → 6.471 | 0.92× | 2.008 → 2.548 |
| fib | 665.56 → 711.41 | +6.9% | 377840 → 378048 | +0.1% | 7.131 → 7.317 | 0.97× | 1.007 → 1.412 |
| map | 619.16 → 586.11 | -5.3% | 378256 → 378480 | +0.1% | 4.506 → 4.403 | 1.02× | 0.545 → 0.555 |
| strings | 631.41 → 659.23 | +4.4% | 377856 → 378064 | +0.1% | 20.465 → 19.273 | 1.06× | 3.300 → 2.150 |
| utf8 | 749.16 → 728.13 | -2.8% | 394896 → 395104 | +0.1% | 31.615 → 28.572 | 1.11× | 5.296 → 3.430 |
| laps | 749.45 → 811.77 | +8.3% | 378144 → 378144 | +0.0% | 16.685 → 18.104 | 0.92× | 2.794 → 2.453 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

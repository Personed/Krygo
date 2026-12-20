# Default Rust backend comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T18:14:09+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 120 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 345.79 → 360.88 | +4.4% | 363552 → 363512 | -0.0% | 0.670 → 0.670 | 1.00× | 0.014 → 0.014 |
| list | 357.28 → 355.05 | -0.6% | 364224 → 363672 | -0.2% | 0.675 → 0.658 | 1.03× | 0.020 → 0.019 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison · 2,097,152 entries

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T18:14:21+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 349.25 → 362.36 | +3.8% | 363552 → 363512 | -0.0% | 3.661 → 1.754 | 2.09× | 0.037 → 0.017 |
| list | 359.43 → 354.35 | -1.4% | 364288 → 363672 | -0.2% | 16.426 → 5.295 | 3.10× | 0.275 → 0.062 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T18:14:28+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 120 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 548.11 → 519.79 | -5.2% | 377600 → 377600 | +0.0% | 3.154 → 3.089 | 1.02× | 0.341 → 0.325 |
| list | 445.87 → 446.05 | +0.0% | 377600 → 377600 | +0.0% | 4.123 → 4.200 | 0.98× | 0.781 → 0.826 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

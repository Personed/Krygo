# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T02:22:04+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 120 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 505.95 → 524.44 | +3.7% | 377840 → 377840 | +0.0% | 3.921 → 3.852 | 1.02× | 0.453 → 0.407 |
| list | 510.90 → 499.80 | -2.2% | 377840 → 377840 | +0.0% | 3.543 → 3.558 | 1.00× | 0.217 → 0.205 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

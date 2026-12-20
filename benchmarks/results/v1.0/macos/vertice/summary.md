# Vértice championship with Rust · 180 seasons and 720 races

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T08:11:37+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| vertice | 1438.08 → 1386.42 | -3.6% | 477280 → 443936 | -7.0% | 81.554 → 81.006 | 1.01× | 1.703 → 2.378 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Vértice championship with Rust · 180 seasons and 720 races

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T02:24:21+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| vertice | 873.71 → 857.43 | -1.9% | 462784 → 461488 | -0.3% | 75.374 → 67.019 | 1.12× | 0.737 → 2.192 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

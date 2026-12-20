# Vértice championship with Rust · 180 seasons and 720 races

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T16:33:53+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| vertice | 1445.72 → 1417.55 | -1.9% | 461704 → 460808 | -0.2% | 108.315 → 102.679 | 1.05× | 8.509 → 7.390 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

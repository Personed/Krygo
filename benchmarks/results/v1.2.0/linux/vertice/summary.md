# Vértice championship with Rust · 180 seasons and 720 races

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-21T02:07:06+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| vertice | 692.72 → 682.56 | -1.5% | 462784 → 461488 | -0.3% | 50.613 → 44.712 | 1.13× | 0.179 → 0.443 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

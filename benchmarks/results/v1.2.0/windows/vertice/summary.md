# Vértice championship with Rust · 180 seasons and 720 races

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T03:12:09+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| vertice | 1294.70 → 1257.91 | -2.8% | 266240 → 264192 | -0.8% | 130.798 → 117.639 | 1.11× | 1.566 → 2.948 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

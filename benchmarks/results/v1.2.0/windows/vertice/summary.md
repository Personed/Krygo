# Vértice championship with Rust · 180 seasons and 720 races

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T02:09:12+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| vertice | 1394.10 → 1355.28 | -2.8% | 266240 → 264192 | -0.8% | 139.720 → 127.611 | 1.09× | 1.510 → 3.991 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

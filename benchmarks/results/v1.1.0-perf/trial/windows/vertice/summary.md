# Vértice championship with Rust · 180 seasons and 720 races

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:04:27+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| vertice | 2315.48 → 2312.33 | -0.1% | 267264 → 267264 | +0.0% | 253.741 → 245.786 | 1.03× | 8.186 → 13.489 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

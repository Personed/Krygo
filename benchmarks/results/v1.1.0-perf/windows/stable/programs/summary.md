# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:11:28+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 519.24 → 518.22 | -0.2% | 171520 → 171520 | +0.0% | 10.050 → 10.018 | 1.00× | 0.066 → 0.096 |
| fib | 617.65 → 766.72 | +24.1% | 173568 → 173568 | +0.0% | 8.057 → 7.940 | 1.01× | 0.228 → 0.157 |
| vertice | 1344.16 → 1354.53 | +0.8% | 267264 → 267264 | +0.0% | 125.307 → 124.598 | 1.01× | 1.031 → 0.627 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

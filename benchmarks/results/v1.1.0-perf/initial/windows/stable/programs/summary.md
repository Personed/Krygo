# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:53:53+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 467.85 → 462.65 | -1.1% | 171520 → 171520 | +0.0% | 8.633 → 8.601 | 1.00× | 0.143 → 0.114 |
| fib | 463.71 → 473.00 | +2.0% | 173568 → 173568 | +0.0% | 6.061 → 6.021 | 1.01× | 0.102 → 0.074 |
| vertice | 1053.21 → 1052.59 | -0.1% | 267264 → 267264 | +0.0% | 97.978 → 97.887 | 1.00× | 1.568 → 0.976 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

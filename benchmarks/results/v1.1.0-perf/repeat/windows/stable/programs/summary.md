# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:59:26+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 716.86 → 702.91 | -1.9% | 171520 → 171520 | +0.0% | 13.395 → 13.395 | 1.00× | 0.130 → 0.158 |
| fib | 762.63 → 763.69 | +0.1% | 173568 → 173568 | +0.0% | 11.234 → 11.188 | 1.00× | 0.311 → 0.387 |
| vertice | 1864.93 → 1834.25 | -1.6% | 267264 → 267264 | +0.0% | 165.418 → 163.646 | 1.01× | 2.154 → 1.811 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

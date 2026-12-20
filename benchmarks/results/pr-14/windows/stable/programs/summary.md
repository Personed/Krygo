# Default Rust backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T18:19:03+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 765.82 → 682.72 | -10.9% | 170496 → 171520 | +0.6% | 20.800 → 12.892 | 1.61× | 0.269 → 0.250 |
| fib | 774.40 → 695.33 | -10.2% | 171008 → 173568 | +1.5% | 10.552 → 10.125 | 1.04× | 0.210 → 0.163 |
| vertice | 2590.26 → 1659.47 | -35.9% | 266240 → 267264 | +0.4% | 199.714 → 161.050 | 1.24× | 5.353 → 1.824 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

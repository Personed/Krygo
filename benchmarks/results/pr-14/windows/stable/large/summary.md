# Default Rust backend comparison · 2,097,152 entries

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T18:18:38+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 764.11 → 700.81 | -8.3% | 170496 → 171008 | +0.3% | 10.725 → 9.246 | 1.16× | 0.132 → 0.113 |
| list | 783.61 → 684.93 | -12.6% | 171008 → 171520 | +0.3% | 21.090 → 11.883 | 1.77× | 0.269 → 0.284 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:03:05+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 603.22 → 605.01 | +0.3% | 171520 → 171520 | +0.0% | 11.588 → 11.578 | 1.00× | 0.255 → 0.256 |
| fib | 646.01 → 636.46 | -1.5% | 173568 → 173568 | +0.0% | 8.802 → 8.767 | 1.00× | 0.223 → 0.158 |
| vertice | 1477.08 → 1460.38 | -1.1% | 267264 → 267264 | +0.0% | 146.348 → 146.061 | 1.00× | 4.312 → 3.520 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

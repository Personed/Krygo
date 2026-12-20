# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:04:19+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 467.47 → 477.64 | +2.2% | 171520 → 171520 | +0.0% | 9.187 → 9.168 | 1.00× | 0.173 → 0.113 |
| fib | 492.72 → 493.51 | +0.2% | 173568 → 173568 | +0.0% | 7.489 → 7.392 | 1.01× | 0.292 → 0.312 |
| vertice | 1145.85 → 1154.72 | +0.8% | 267264 → 267264 | +0.0% | 97.595 → 98.121 | 0.99× | 2.548 → 2.764 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison · 2,097,152 entries

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:08:24+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 549.92 → 543.72 | -1.1% | 171008 → 171008 | +0.0% | 6.921 → 6.925 | 1.00× | 0.092 → 0.145 |
| list | 592.16 → 545.02 | -8.0% | 171520 → 171520 | +0.0% | 9.190 → 9.280 | 0.99× | 0.169 → 0.241 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

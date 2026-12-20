# Default Rust backend comparison · 2,097,152 entries

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T17:35:35+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 526.68 → 471.84 | -10.4% | 170496 → 171520 | +0.6% | 6.416 → 6.675 | 0.96× | 0.051 → 0.072 |
| list | 490.86 → 432.46 | -11.9% | 171008 → 172032 | +0.6% | 12.444 → 14.066 | 0.88× | 0.200 → 0.228 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

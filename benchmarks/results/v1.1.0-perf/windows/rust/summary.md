# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:11:02+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 668.41 → 661.20 | -1.1% | 171520 → 171520 | +0.0% | 12.297 → 12.298 | 1.00× | 0.108 → 0.083 |
| fib | 688.03 → 690.18 | +0.3% | 173568 → 173568 | +0.0% | 9.842 → 9.832 | 1.00× | 0.110 → 0.066 |
| primes | 674.85 → 676.79 | +0.3% | 171520 → 171520 | +0.0% | 53.321 → 53.154 | 1.00× | 0.549 → 0.513 |
| laps | 839.90 → 865.37 | +3.0% | 178176 → 178176 | +0.0% | 30.379 → 30.483 | 1.00× | 3.888 → 2.342 |
| utf8 | 792.94 → 816.64 | +3.0% | 188928 → 188928 | +0.0% | 40.763 → 40.846 | 1.00× | 0.923 → 0.692 |
| list | 679.48 → 670.31 | -1.4% | 171520 → 171520 | +0.0% | 7.965 → 7.893 | 1.01× | 0.127 → 0.093 |
| map | 1031.74 → 1040.11 | +0.8% | 186368 → 186368 | +0.0% | 9.787 → 9.893 | 0.99× | 0.340 → 0.536 |
| strings | 893.31 → 954.58 | +6.9% | 177152 → 177152 | +0.0% | 25.043 → 24.325 | 1.03× | 3.115 → 2.930 |
| gc | 880.83 → 910.33 | +3.3% | 173056 → 173056 | +0.0% | 31.185 → 29.090 | 1.07× | 0.825 → 2.797 |
| inspect | 678.97 → 683.17 | +0.6% | 171008 → 171008 | +0.0% | 7.941 → 7.869 | 1.01× | 0.081 → 0.097 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

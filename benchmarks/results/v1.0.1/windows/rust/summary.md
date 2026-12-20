# Default Rust backend comparison

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T16:35:08+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 815.78 → 758.28 | -7.0% | 170496 → 170496 | +0.0% | 19.799 → 20.140 | 0.98× | 0.146 → 0.070 |
| fib | 824.93 → 770.37 | -6.6% | 171008 → 171008 | +0.0% | 10.546 → 10.382 | 1.02× | 0.105 → 0.076 |
| primes | 820.78 → 769.61 | -6.2% | 170496 → 170496 | +0.0% | 73.832 → 73.825 | 1.00× | 0.151 → 0.275 |
| laps | 912.75 → 845.63 | -7.4% | 179712 → 179200 | -0.3% | 52.892 → 39.721 | 1.33× | 0.638 → 0.359 |
| utf8 | 911.93 → 847.97 | -7.0% | 190976 → 190464 | -0.3% | 87.873 → 72.819 | 1.21× | 0.477 → 0.480 |
| list | 959.05 → 1031.11 | +7.5% | 171008 → 171008 | +0.0% | 8.982 → 8.918 | 1.01× | 0.246 → 0.458 |
| map | 1152.55 → 1072.80 | -6.9% | 185344 → 183808 | -0.8% | 8.839 → 8.661 | 1.02× | 0.077 → 0.101 |
| strings | 925.37 → 869.59 | -6.0% | 175616 → 175104 | -0.3% | 35.069 → 23.147 | 1.52× | 0.460 → 0.284 |
| gc | 1176.34 → 1095.55 | -6.9% | 172544 → 172032 | -0.3% | 56.820 → 34.855 | 1.63× | 4.190 → 4.251 |
| inspect | 1387.67 → 1181.51 | -14.9% | 171008 → 170496 | -0.3% | 10.003 → 9.832 | 1.02× | 0.400 → 0.754 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

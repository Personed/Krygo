# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:08:44+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 519.68 → 523.97 | +0.8% | 171520 → 171520 | +0.0% | 10.007 → 10.017 | 1.00× | 0.123 → 0.089 |
| primes | 525.78 → 533.82 | +1.5% | 171520 → 171520 | +0.0% | 46.148 → 46.060 | 1.00× | 0.196 → 0.198 |
| gc | 550.18 → 559.81 | +1.8% | 173056 → 173056 | +0.0% | 16.163 → 16.136 | 1.00× | 0.260 → 0.191 |
| list | 616.67 → 588.87 | -4.5% | 171520 → 171520 | +0.0% | 6.031 → 6.013 | 1.00× | 0.090 → 0.068 |
| inspect | 539.51 → 539.10 | -0.1% | 171008 → 171008 | +0.0% | 6.026 → 6.038 | 1.00× | 0.084 → 0.075 |
| fib | 533.64 → 537.91 | +0.8% | 173568 → 173568 | +0.0% | 7.605 → 7.587 | 1.00× | 0.066 → 0.094 |
| map | 695.56 → 620.31 | -10.8% | 186368 → 186368 | +0.0% | 6.221 → 6.189 | 1.01× | 0.069 → 0.039 |
| strings | 584.33 → 567.92 | -2.8% | 177152 → 177152 | +0.0% | 15.030 → 14.966 | 1.00× | 0.144 → 0.105 |
| utf8 | 535.10 → 535.23 | +0.0% | 188928 → 188928 | +0.0% | 26.800 → 26.716 | 1.00× | 0.214 → 0.197 |
| laps | 638.63 → 572.14 | -10.4% | 178176 → 178176 | +0.0% | 18.216 → 18.193 | 1.00× | 0.230 → 0.233 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:55:54+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 710.24 → 707.01 | -0.5% | 171520 → 171520 | +0.0% | 13.466 → 13.492 | 1.00× | 0.115 → 0.125 |
| primes | 710.76 → 723.05 | +1.7% | 171520 → 171520 | +0.0% | 54.419 → 54.370 | 1.00× | 0.251 → 0.240 |
| gc | 740.96 → 739.81 | -0.2% | 173056 → 173056 | +0.0% | 21.801 → 21.929 | 0.99× | 0.260 → 0.263 |
| list | 714.47 → 712.08 | -0.3% | 171520 → 171520 | +0.0% | 8.711 → 8.750 | 1.00× | 0.116 → 0.193 |
| inspect | 728.37 → 726.16 | -0.3% | 171008 → 171008 | +0.0% | 8.735 → 8.781 | 0.99× | 0.142 → 0.138 |
| fib | 731.92 → 728.03 | -0.5% | 173568 → 173568 | +0.0% | 10.995 → 11.041 | 1.00× | 0.165 → 0.188 |
| map | 832.54 → 845.62 | +1.6% | 186368 → 186368 | +0.0% | 9.458 → 9.405 | 1.01× | 0.227 → 0.215 |
| strings | 780.86 → 777.15 | -0.5% | 177152 → 177152 | +0.0% | 21.273 → 21.343 | 1.00× | 0.327 → 0.204 |
| utf8 | 708.10 → 700.11 | -1.1% | 188928 → 188928 | +0.0% | 35.305 → 35.650 | 0.99× | 0.209 → 0.257 |
| laps | 783.61 → 783.81 | +0.0% | 178176 → 178176 | +0.0% | 25.682 → 25.544 | 1.01× | 0.302 → 0.274 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

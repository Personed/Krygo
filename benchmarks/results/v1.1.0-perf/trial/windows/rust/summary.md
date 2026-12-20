# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:04:27+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 698.56 → 701.35 | +0.4% | 171520 → 171520 | +0.0% | 13.180 → 13.113 | 1.01× | 0.237 → 0.123 |
| fib | 716.49 → 715.54 | -0.1% | 173568 → 173568 | +0.0% | 10.499 → 10.403 | 1.01× | 0.208 → 0.187 |
| primes | 712.39 → 705.74 | -0.9% | 171520 → 171520 | +0.0% | 54.094 → 53.995 | 1.00× | 0.196 → 0.210 |
| laps | 776.26 → 766.05 | -1.3% | 178176 → 178176 | +0.0% | 26.026 → 25.619 | 1.02× | 0.409 → 0.434 |
| utf8 | 709.05 → 710.56 | +0.2% | 188928 → 188928 | +0.0% | 41.282 → 41.287 | 1.00× | 0.230 → 0.407 |
| list | 706.22 → 707.94 | +0.2% | 171520 → 171520 | +0.0% | 8.395 → 8.456 | 0.99× | 0.165 → 0.206 |
| map | 812.66 → 819.92 | +0.9% | 186368 → 186368 | +0.0% | 8.638 → 8.598 | 1.00× | 0.160 → 0.149 |
| strings | 759.29 → 779.87 | +2.7% | 177152 → 177152 | +0.0% | 22.673 → 23.867 | 0.95× | 1.995 → 3.093 |
| gc | 899.03 → 948.62 | +5.5% | 173056 → 173056 | +0.0% | 27.775 → 28.019 | 0.99× | 3.874 → 4.551 |
| inspect | 729.75 → 781.43 | +7.1% | 171008 → 171008 | +0.0% | 8.239 → 8.125 | 1.01× | 0.175 → 0.161 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

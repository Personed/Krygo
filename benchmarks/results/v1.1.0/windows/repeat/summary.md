# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T20:59:59+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 634.31 → 628.89 | -0.9% | 171520 → 171520 | +0.0% | 12.010 → 12.096 | 0.99× | 0.167 → 0.194 |
| primes | 624.49 → 627.19 | +0.4% | 171520 → 171520 | +0.0% | 52.468 → 52.669 | 1.00× | 0.394 → 0.483 |
| gc | 636.03 → 633.26 | -0.4% | 173056 → 173056 | +0.0% | 18.724 → 18.765 | 1.00× | 0.463 → 0.364 |
| list | 627.89 → 619.65 | -1.3% | 171520 → 171520 | +0.0% | 7.326 → 7.299 | 1.00× | 0.181 → 0.154 |
| inspect | 645.25 → 633.85 | -1.8% | 171008 → 171008 | +0.0% | 7.190 → 7.136 | 1.01× | 0.186 → 0.170 |
| fib | 646.55 → 639.14 | -1.1% | 173568 → 173568 | +0.0% | 9.140 → 9.073 | 1.01× | 0.220 → 0.196 |
| map | 723.03 → 744.11 | +2.9% | 186368 → 186368 | +0.0% | 7.467 → 7.388 | 1.01× | 0.170 → 0.151 |
| strings | 686.17 → 703.29 | +2.5% | 177152 → 177152 | +0.0% | 17.375 → 17.369 | 1.00× | 0.299 → 0.247 |
| utf8 | 625.74 → 619.43 | -1.0% | 188928 → 188928 | +0.0% | 30.595 → 30.577 | 1.00× | 0.396 → 0.387 |
| laps | 672.85 → 671.10 | -0.3% | 178176 → 178176 | +0.0% | 21.030 → 21.029 | 1.00× | 0.335 → 0.394 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

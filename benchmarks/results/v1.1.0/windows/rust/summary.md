# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:00:56+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 452.21 → 455.07 | +0.6% | 171520 → 171520 | +0.0% | 8.425 → 8.396 | 1.00× | 0.086 → 0.066 |
| fib | 447.69 → 452.33 | +1.0% | 173568 → 173568 | +0.0% | 6.127 → 6.105 | 1.00× | 0.073 → 0.042 |
| primes | 450.29 → 451.52 | +0.3% | 171520 → 171520 | +0.0% | 41.662 → 41.810 | 1.00× | 0.289 → 0.230 |
| laps | 500.23 → 504.15 | +0.8% | 178176 → 178176 | +0.0% | 15.598 → 15.484 | 1.01× | 0.255 → 0.213 |
| utf8 | 464.40 → 466.53 | +0.5% | 188928 → 188928 | +0.0% | 28.383 → 28.635 | 0.99× | 0.266 → 0.403 |
| list | 459.02 → 455.04 | -0.9% | 171520 → 171520 | +0.0% | 5.449 → 5.475 | 1.00× | 0.071 → 0.115 |
| map | 515.60 → 532.35 | +3.2% | 186368 → 186368 | +0.0% | 5.801 → 5.716 | 1.01× | 0.175 → 0.127 |
| strings | 503.62 → 507.79 | +0.8% | 177152 → 177152 | +0.0% | 13.018 → 12.910 | 1.01× | 0.580 → 0.465 |
| gc | 476.08 → 473.37 | -0.6% | 173056 → 173056 | +0.0% | 13.709 → 13.858 | 0.99× | 0.318 → 0.343 |
| inspect | 468.85 → 469.82 | +0.2% | 171008 → 171008 | +0.0% | 5.555 → 5.556 | 1.00× | 0.222 → 0.133 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

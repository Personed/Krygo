# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:00:56+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 95.02 → 95.32 | +0.3% | 39936 → 39936 | +0.0% | 14.728 → 14.798 | 1.00× | 0.098 → 0.181 |
| fib | 91.55 → 90.08 | -1.6% | 39936 → 39936 | +0.0% | 9.703 → 9.700 | 1.00× | 0.056 → 0.047 |
| primes | 96.72 → 97.97 | +1.3% | 39936 → 39936 | +0.0% | 57.231 → 56.896 | 1.01× | 0.719 → 0.548 |
| laps | 198.46 → 198.62 | +0.1% | 46080 → 46080 | +0.0% | 35.863 → 36.005 | 1.00× | 0.285 → 0.350 |
| utf8 | 244.66 → 246.99 | +1.0% | 61952 → 61952 | +0.0% | 22.494 → 22.678 | 0.99× | 0.450 → 0.568 |
| list | 158.99 → 158.95 | -0.0% | 44032 → 44032 | +0.0% | 5.342 → 5.366 | 1.00× | 0.053 → 0.074 |
| map | 191.11 → 189.37 | -0.9% | 45568 → 45568 | +0.0% | 5.856 → 5.850 | 1.00× | 0.138 → 0.095 |
| strings | 215.70 → 213.94 | -0.8% | 48128 → 48128 | +0.0% | 16.138 → 16.103 | 1.00× | 0.162 → 0.149 |
| gc | 171.61 → 176.20 | +2.7% | 45568 → 45568 | +0.0% | 23.758 → 23.659 | 1.00× | 0.293 → 0.527 |
| inspect | 137.73 → 141.30 | +2.6% | 43008 → 43008 | +0.0% | 5.433 → 5.397 | 1.01× | 0.077 → 0.100 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

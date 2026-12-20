# Native executable comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:00:56+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 4.64 → 4.71 | +1.6% | 2560 → 2560 | +0.0% | 12.128 → 12.107 | 1.00× | 0.165 → 0.157 |
| fib | 4.69 → 4.72 | +0.5% | 2048 → 2048 | +0.0% | 9.242 → 9.117 | 1.01× | 0.164 → 0.153 |
| primes | 4.72 → 4.71 | -0.3% | 2560 → 2560 | +0.0% | 57.843 → 57.578 | 1.00× | 0.520 → 0.539 |
| calls | 4.73 → 4.75 | +0.5% | 2560 → 2560 | +0.0% | 7.890 → 7.714 | 1.02× | 0.176 → 0.133 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

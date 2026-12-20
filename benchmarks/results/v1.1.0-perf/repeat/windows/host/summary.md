# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:58:09+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 152.81 → 147.23 | -3.6% | 39936 → 39936 | +0.0% | 20.444 → 20.407 | 1.00× | 0.289 → 0.165 |
| fib | 145.71 → 140.70 | -3.4% | 39936 → 39936 | +0.0% | 15.131 → 15.092 | 1.00× | 0.098 → 0.162 |
| primes | 157.49 → 154.96 | -1.6% | 39936 → 39936 | +0.0% | 75.761 → 75.782 | 1.00× | 0.581 → 0.628 |
| laps | 316.35 → 315.50 | -0.3% | 46080 → 46080 | +0.0% | 42.295 → 42.180 | 1.00× | 0.315 → 0.298 |
| utf8 | 391.39 → 391.61 | +0.1% | 61952 → 61952 | +0.0% | 37.152 → 36.966 | 1.01× | 0.189 → 0.211 |
| list | 238.49 → 239.99 | +0.6% | 44032 → 44032 | +0.0% | 8.178 → 8.134 | 1.01× | 0.084 → 0.125 |
| map | 287.88 → 287.15 | -0.3% | 45568 → 45568 | +0.0% | 9.054 → 9.117 | 0.99× | 0.122 → 0.141 |
| strings | 322.46 → 327.92 | +1.7% | 48128 → 48128 | +0.0% | 27.852 → 27.840 | 1.00× | 0.157 → 0.101 |
| gc | 264.62 → 265.33 | +0.3% | 45568 → 45568 | +0.0% | 35.526 → 35.848 | 0.99× | 0.184 → 0.257 |
| inspect | 214.74 → 211.98 | -1.3% | 43008 → 43008 | +0.0% | 8.119 → 8.103 | 1.00× | 0.113 → 0.078 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

# C11 backend comparison

Baseline `2431e67637dbda441871bdc6407976b414a823af`

Candidate `72f3e04bcc88b18b88f43674223510601f3945ef`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T20:28:04+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 116.59 → 115.05 | -1.3% | 39936 → 39936 | +0.0% | 18.527 → 18.573 | 1.00× | 0.166 → 0.231 |
| fib | 113.47 → 110.84 | -2.3% | 39936 → 39936 | +0.0% | 12.059 → 12.072 | 1.00× | 0.119 → 0.080 |
| primes | 118.66 → 119.93 | +1.1% | 39936 → 39936 | +0.0% | 72.331 → 72.329 | 1.00× | 0.170 → 0.332 |
| laps | 245.74 → 251.85 | +2.5% | 45568 → 45568 | +0.0% | 48.513 → 48.370 | 1.00× | 0.598 → 0.419 |
| utf8 | 318.88 → 324.07 | +1.6% | 61440 → 61440 | +0.0% | 29.769 → 29.716 | 1.00× | 0.232 → 0.092 |
| list | 206.17 → 204.45 | -0.8% | 44032 → 44032 | +0.0% | 7.235 → 7.287 | 0.99× | 0.120 → 0.297 |
| map | 241.24 → 240.09 | -0.5% | 45568 → 45568 | +0.0% | 8.150 → 8.125 | 1.00× | 0.118 → 0.153 |
| strings | 272.40 → 275.29 | +1.1% | 48128 → 48128 | +0.0% | 20.284 → 20.239 | 1.00× | 0.561 → 0.482 |
| gc | 212.41 → 212.63 | +0.1% | 45568 → 45568 | +0.0% | 28.852 → 29.035 | 0.99× | 0.279 → 0.310 |
| inspect | 169.54 → 167.95 | -0.9% | 43008 → 43008 | +0.0% | 6.619 → 6.616 | 1.00× | 0.152 → 0.054 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

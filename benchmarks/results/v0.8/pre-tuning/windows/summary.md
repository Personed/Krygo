# C11 backend comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `1003163a74ffe7251060f540dcaefecea906b76b`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T19:52:07+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 95.94 → 96.25 | +0.3% | 39936 → 39936 | +0.0% | 14.272 → 14.327 | 1.00× | 0.121 → 0.161 |
| fib | 90.15 → 88.61 | -1.7% | 39936 → 39936 | +0.0% | 9.523 → 9.531 | 1.00× | 0.221 → 0.170 |
| primes | 96.62 → 95.47 | -1.2% | 39936 → 39936 | +0.0% | 56.515 → 56.478 | 1.00× | 0.316 → 0.189 |
| laps | 206.67 → 204.77 | -0.9% | 45568 → 45568 | +0.0% | 37.911 → 38.431 | 0.99× | 0.419 → 0.370 |
| utf8 | 250.31 → 250.86 | +0.2% | 61952 → 61440 | -0.8% | 25.480 → 23.300 | 1.09× | 0.413 → 0.215 |
| list | 159.99 → 156.61 | -2.1% | 44544 → 44032 | -1.1% | 5.485 → 5.395 | 1.02× | 0.085 → 0.044 |
| map | 185.05 → 184.51 | -0.3% | 46080 → 45568 | -1.1% | 6.396 → 5.815 | 1.10× | 0.085 → 0.102 |
| strings | 210.46 → 206.32 | -2.0% | 48128 → 48128 | +0.0% | 16.082 → 15.309 | 1.05× | 0.171 → 0.195 |
| gc | 169.92 → 166.78 | -1.8% | 45568 → 45568 | +0.0% | 23.275 → 23.342 | 1.00× | 0.617 → 0.300 |
| inspect | 140.35 → 137.15 | -2.3% | 43008 → 43008 | +0.0% | 51.789 → 5.914 | 8.76× | 1.162 → 0.341 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

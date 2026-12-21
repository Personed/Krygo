# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T02:25:10+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 91.34 → 92.86 | +1.7% | 39936 → 39936 | +0.0% | 14.847 → 14.786 | 1.00× | 0.123 → 0.174 |
| fib | 88.46 → 92.23 | +4.3% | 39936 → 39936 | +0.0% | 9.747 → 9.742 | 1.00× | 0.114 → 0.095 |
| primes | 94.30 → 96.04 | +1.9% | 39936 → 39936 | +0.0% | 57.356 → 57.224 | 1.00× | 0.527 → 0.341 |
| laps | 203.55 → 200.68 | -1.4% | 46080 → 46080 | +0.0% | 36.362 → 36.346 | 1.00× | 0.377 → 0.472 |
| utf8 | 249.70 → 258.18 | +3.4% | 61952 → 61952 | +0.0% | 22.574 → 22.650 | 1.00× | 0.142 → 0.153 |
| list | 152.96 → 155.88 | +1.9% | 44032 → 44032 | +0.0% | 5.343 → 5.309 | 1.01× | 0.073 → 0.058 |
| map | 182.14 → 190.90 | +4.8% | 45568 → 45568 | +0.0% | 5.791 → 5.762 | 1.01× | 0.048 → 0.049 |
| strings | 209.50 → 216.17 | +3.2% | 48128 → 48128 | +0.0% | 16.122 → 14.296 | 1.13× | 0.144 → 0.155 |
| gc | 169.98 → 170.93 | +0.6% | 45568 → 45568 | +0.0% | 23.211 → 23.665 | 0.98× | 0.171 → 0.208 |
| inspect | 139.19 → 135.85 | -2.4% | 43008 → 43008 | +0.0% | 5.298 → 5.215 | 1.02× | 0.078 → 0.075 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

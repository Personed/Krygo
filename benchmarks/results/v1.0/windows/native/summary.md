# Native executable comparison

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T08:12:24+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 6.84 → 6.88 | +0.6% | 2560 → 2560 | +0.0% | 16.221 → 16.170 | 1.00× | 0.232 → 0.311 |
| fib | 8.00 → 8.46 | +5.8% | 2048 → 2048 | +0.0% | 14.014 → 14.032 | 1.00× | 0.150 → 0.159 |
| primes | 7.09 → 7.05 | -0.5% | 2560 → 2560 | +0.0% | 73.904 → 73.690 | 1.00× | 0.328 → 0.187 |
| calls | 6.84 → 6.79 | -0.8% | 2560 → 2560 | +0.0% | 12.197 → 12.283 | 0.99× | 0.154 → 0.162 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

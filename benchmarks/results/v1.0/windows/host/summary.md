# C11 backend comparison

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T08:12:24+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 142.55 → 146.13 | +2.5% | 39936 → 39936 | +0.0% | 20.058 → 19.969 | 1.00× | 0.159 → 0.106 |
| fib | 136.82 → 139.18 | +1.7% | 39936 → 39936 | +0.0% | 14.906 → 14.723 | 1.01× | 0.176 → 0.141 |
| primes | 150.19 → 147.29 | -1.9% | 39936 → 39936 | +0.0% | 75.085 → 75.004 | 1.00× | 0.169 → 0.299 |
| laps | 305.90 → 307.99 | +0.7% | 46080 → 46080 | +0.0% | 42.134 → 42.240 | 1.00× | 0.225 → 0.312 |
| utf8 | 385.76 → 385.40 | -0.1% | 61952 → 61952 | +0.0% | 37.330 → 37.233 | 1.00× | 0.248 → 0.255 |
| list | 240.07 → 239.87 | -0.1% | 44032 → 44032 | +0.0% | 8.514 → 8.653 | 0.98× | 0.216 → 0.280 |
| map | 286.29 → 287.73 | +0.5% | 45568 → 45568 | +0.0% | 9.093 → 9.066 | 1.00× | 0.069 → 0.132 |
| strings | 346.42 → 342.46 | -1.1% | 48128 → 48128 | +0.0% | 29.192 → 28.952 | 1.01× | 0.675 → 0.515 |
| gc | 283.54 → 286.92 | +1.2% | 45568 → 45568 | +0.0% | 46.053 → 52.266 | 0.88× | 7.214 → 6.842 |
| inspect | 212.31 → 214.48 | +1.0% | 43008 → 43008 | +0.0% | 8.308 → 8.519 | 0.98× | 0.262 → 0.336 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

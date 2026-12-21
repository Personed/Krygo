# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T01:13:13+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 111.98 → 112.51 | +0.5% | 39936 → 39936 | +0.0% | 16.944 → 16.972 | 1.00× | 0.071 → 0.057 |
| fib | 105.61 → 107.42 | +1.7% | 39936 → 39936 | +0.0% | 11.348 → 11.326 | 1.00× | 0.081 → 0.043 |
| primes | 115.06 → 115.72 | +0.6% | 39936 → 39936 | +0.0% | 64.707 → 64.658 | 1.00× | 0.170 → 0.126 |
| laps | 240.76 → 239.75 | -0.4% | 46080 → 46080 | +0.0% | 32.982 → 32.932 | 1.00× | 0.235 → 0.148 |
| utf8 | 302.21 → 311.07 | +2.9% | 61952 → 61952 | +0.0% | 30.862 → 31.818 | 0.97× | 0.274 → 0.274 |
| list | 188.09 → 186.65 | -0.8% | 44032 → 44032 | +0.0% | 6.276 → 6.216 | 1.01× | 0.091 → 0.059 |
| map | 221.86 → 228.24 | +2.9% | 45568 → 45568 | +0.0% | 6.840 → 6.787 | 1.01× | 0.057 → 0.089 |
| strings | 250.64 → 261.01 | +4.1% | 48128 → 48128 | +0.0% | 21.515 → 18.405 | 1.17× | 0.088 → 0.092 |
| gc | 202.92 → 201.32 | -0.8% | 45568 → 45568 | +0.0% | 32.709 → 33.239 | 0.98× | 0.161 → 0.161 |
| inspect | 163.71 → 166.29 | +1.6% | 43008 → 43008 | +0.0% | 6.124 → 6.048 | 1.01× | 0.041 → 0.037 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

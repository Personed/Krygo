# Native executable comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `1003163a74ffe7251060f540dcaefecea906b76b`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T19:52:07+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 97.29 → 5.86 | -94.0% | 39936 → 2560 | -93.6% | 15.056 → 19.832 | 0.76× | 0.184 → 0.232 |
| fib | 91.24 → 5.95 | -93.5% | 39936 → 2560 | -93.6% | 9.937 → 11.429 | 0.87× | 0.251 → 0.125 |
| primes | 98.79 → 5.91 | -94.0% | 39936 → 2560 | -93.6% | 56.797 → 67.708 | 0.84× | 0.347 → 0.265 |
| calls | 91.24 → 5.86 | -93.6% | 39424 → 2560 | -93.5% | 7.788 → 9.727 | 0.80× | 0.073 → 0.067 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

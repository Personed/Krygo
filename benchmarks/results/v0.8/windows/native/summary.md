# Native executable comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `8227553625314ed1c688273b020b76421855ddcc`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T19:58:49+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 116.86 → 6.76 | -94.2% | 39936 → 2560 | -93.6% | 17.694 → 21.282 | 0.83× | 0.289 → 0.314 |
| fib | 116.06 → 7.14 | -93.9% | 39936 → 2560 | -93.6% | 11.966 → 15.173 | 0.79× | 0.280 → 0.257 |
| primes | 121.55 → 6.98 | -94.3% | 39936 → 2560 | -93.6% | 65.463 → 77.052 | 0.85× | 0.208 → 0.261 |
| calls | 116.91 → 7.04 | -94.0% | 39424 → 2560 | -93.5% | 9.695 → 13.077 | 0.74× | 0.240 → 0.154 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

# C11 backend comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `8227553625314ed1c688273b020b76421855ddcc`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T19:58:49+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 114.09 → 115.09 | +0.9% | 39936 → 39936 | +0.0% | 17.493 → 17.514 | 1.00× | 0.305 → 0.357 |
| fib | 113.75 → 113.89 | +0.1% | 39936 → 39936 | +0.0% | 12.302 → 12.440 | 0.99× | 0.214 → 0.191 |
| primes | 126.29 → 123.57 | -2.2% | 39936 → 39936 | +0.0% | 65.706 → 65.644 | 1.00× | 0.085 → 0.161 |
| laps | 242.72 → 243.65 | +0.4% | 45568 → 45568 | +0.0% | 37.349 → 37.275 | 1.00× | 0.175 → 0.248 |
| utf8 | 315.35 → 315.32 | -0.0% | 61952 → 61440 | -0.8% | 35.652 → 31.566 | 1.13× | 0.196 → 0.244 |
| list | 198.77 → 195.38 | -1.7% | 44544 → 44032 | -1.1% | 6.680 → 6.609 | 1.01× | 0.097 → 0.069 |
| map | 231.97 → 233.25 | +0.6% | 46080 → 45568 | -1.1% | 7.426 → 7.000 | 1.06× | 0.114 → 0.092 |
| strings | 263.22 → 258.83 | -1.7% | 48128 → 48128 | +0.0% | 24.099 → 22.875 | 1.05× | 0.340 → 0.461 |
| gc | 207.66 → 211.12 | +1.7% | 45568 → 45568 | +0.0% | 33.392 → 33.661 | 0.99× | 0.198 → 0.288 |
| inspect | 176.94 → 171.81 | -2.9% | 43008 → 43008 | +0.0% | 68.114 → 6.897 | 9.88× | 0.434 → 0.251 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

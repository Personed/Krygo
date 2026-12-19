# C11 backend comparison

Baseline `7211ac38744e9ca78104b54a83d6c1787030acfa`

Candidate `e61e9c669a50d9d9d1543ef153bd9f42d36b63e2`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T19:23:39+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 183.62 → 151.83 | -17.3% | 39936 → 39936 | +0.0% | 20.991 → 21.203 | 0.99× | 0.211 → 0.448 |
| fib | 176.59 → 144.86 | -18.0% | 40448 → 39936 | -1.3% | 16.532 → 16.468 | 1.00× | 0.118 → 0.220 |
| primes | 189.84 → 160.43 | -15.5% | 39936 → 39936 | +0.0% | 77.734 → 75.889 | 1.02× | 0.826 → 0.322 |
| laps | 317.49 → 306.79 | -3.4% | 45568 → 45568 | +0.0% | 65.000 → 47.764 | 1.36× | 0.548 → 0.279 |
| utf8 | 403.87 → 397.24 | -1.6% | 61952 → 61952 | +0.0% | 99.035 → 41.958 | 2.36× | 0.922 → 0.194 |
| list | 269.03 → 247.11 | -8.1% | 44544 → 44544 | +0.0% | 8.740 → 8.661 | 1.01× | 0.164 → 0.105 |
| map | 348.17 → 301.80 | -13.3% | 47104 → 46080 | -2.2% | 11.999 → 11.393 | 1.05× | 0.238 → 0.229 |
| strings | 360.78 → 336.17 | -6.8% | 48128 → 48128 | +0.0% | 116.512 → 31.470 | 3.70× | 0.608 → 0.147 |
| gc | 277.48 → 266.42 | -4.0% | 45056 → 45568 | +1.1% | 62.728 → 37.806 | 1.66× | 0.503 → 0.206 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

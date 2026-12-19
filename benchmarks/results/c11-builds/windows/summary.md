# C11 backend comparison

Baseline `06abc23bee7246250a62ecd55526cf986c429828`

Candidate `98cbcf0b381c1b987707ce3cfffd5feca663cec8`

Intel64 Family 6 Model 173 Stepping 1, GenuineIntel · Windows 2025Server · 4 available CPU(s) · 2026-12-19T16:13:58+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 793.48 → 185.50 | -76.6% | 88568 → 39936 | -54.9% | 30.991 → 26.790 | 1.16× | 1.999 → 1.652 |
| fib | 836.49 → 185.74 | -77.8% | 109523 → 40448 | -63.1% | 18.378 → 15.691 | 1.17× | 0.853 → 0.526 |
| primes | 815.08 → 203.51 | -75.0% | 88568 → 39936 | -54.9% | 114.693 → 74.228 | 1.55× | 2.393 → 1.791 |
| laps | 962.98 → 299.21 | -68.9% | 116649 → 45568 | -60.9% | 67.358 → 66.171 | 1.02× | 1.947 → 1.105 |
| utf8 | 1011.58 → 339.01 | -66.5% | 186455 → 61952 | -66.8% | 115.022 → 100.705 | 1.14× | 4.202 → 6.153 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

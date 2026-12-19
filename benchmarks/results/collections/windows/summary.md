# C11 backend comparison

Baseline `4ce61402621b2ede693afd14e3d234fe58dee455`

Candidate `0e0ede322733f19c3a9431a93b928c5a22b7782f`

Intel64 Family 6 Model 173 Stepping 1, GenuineIntel · Windows 2025Server · 4 available CPU(s) · 2026-12-19T18:58:17+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 136.95 → 141.55 | +3.4% | 39936 → 39936 | +0.0% | 17.235 → 17.289 | 1.00× | 0.125 → 0.228 |
| fib | 123.69 → 124.29 | +0.5% | 40448 → 40448 | +0.0% | 10.983 → 11.014 | 1.00× | 0.104 → 0.117 |
| primes | 140.46 → 138.56 | -1.4% | 39936 → 39936 | +0.0% | 60.344 → 61.489 | 0.98× | 0.835 → 2.548 |
| laps | 227.88 → 225.61 | -1.0% | 45568 → 45568 | +0.0% | 55.615 → 55.320 | 1.01× | 1.461 → 1.327 |
| utf8 | 313.00 → 304.74 | -2.6% | 61952 → 61952 | +0.0% | 80.233 → 79.723 | 1.01× | 1.167 → 0.877 |
| list | 201.32 → 195.13 | -3.1% | 45056 → 44544 | -1.1% | 241.255 → 7.578 | 31.84× | 9.674 → 0.377 |
| map | 228.11 → 237.51 | +4.1% | 46592 → 47104 | +1.1% | 211.991 → 10.769 | 19.69× | 2.579 → 0.519 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

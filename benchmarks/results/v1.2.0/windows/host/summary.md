# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T02:09:12+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 124.59 → 126.05 | +1.2% | 39936 → 39936 | +0.0% | 19.109 → 19.294 | 0.99× | 0.082 → 0.146 |
| fib | 119.81 → 121.32 | +1.3% | 39936 → 39936 | +0.0% | 12.858 → 12.873 | 1.00× | 0.129 → 0.198 |
| primes | 129.20 → 131.74 | +2.0% | 39936 → 39936 | +0.0% | 73.591 → 73.904 | 1.00× | 0.673 → 0.784 |
| laps | 266.63 → 271.28 | +1.7% | 46080 → 46080 | +0.0% | 36.938 → 37.105 | 1.00× | 0.335 → 0.315 |
| utf8 | 337.78 → 346.43 | +2.6% | 61952 → 61952 | +0.0% | 35.162 → 35.871 | 0.98× | 0.482 → 0.482 |
| list | 207.57 → 204.65 | -1.4% | 44032 → 44032 | +0.0% | 6.793 → 6.822 | 1.00× | 0.062 → 0.072 |
| map | 246.56 → 252.06 | +2.2% | 45568 → 45568 | +0.0% | 7.392 → 7.441 | 0.99× | 0.104 → 0.082 |
| strings | 279.43 → 286.03 | +2.4% | 48128 → 48128 | +0.0% | 24.047 → 20.612 | 1.17× | 0.262 → 0.216 |
| gc | 225.29 → 225.68 | +0.2% | 45568 → 45568 | +0.0% | 36.247 → 36.727 | 0.99× | 0.562 → 0.283 |
| inspect | 179.61 → 179.04 | -0.3% | 43008 → 43008 | +0.0% | 6.770 → 6.722 | 1.01× | 0.094 → 0.076 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

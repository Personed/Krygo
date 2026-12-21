# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T03:12:09+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 117.44 → 117.33 | -0.1% | 39936 → 39936 | +0.0% | 17.652 → 17.671 | 1.00× | 0.140 → 0.263 |
| fib | 110.24 → 110.33 | +0.1% | 39936 → 39936 | +0.0% | 11.968 → 12.004 | 1.00× | 0.140 → 0.115 |
| primes | 119.55 → 119.37 | -0.1% | 39936 → 39936 | +0.0% | 65.465 → 66.060 | 0.99× | 0.684 → 0.554 |
| laps | 242.67 → 244.79 | +0.9% | 46080 → 46080 | +0.0% | 33.360 → 33.499 | 1.00× | 0.354 → 0.554 |
| utf8 | 318.22 → 325.65 | +2.3% | 61952 → 61952 | +0.0% | 31.207 → 31.585 | 0.99× | 0.317 → 0.324 |
| list | 188.24 → 190.39 | +1.1% | 44032 → 44032 | +0.0% | 6.325 → 6.297 | 1.00× | 0.088 → 0.076 |
| map | 227.87 → 236.82 | +3.9% | 45568 → 45568 | +0.0% | 7.052 → 7.039 | 1.00× | 0.054 → 0.069 |
| strings | 258.33 → 267.63 | +3.6% | 48128 → 48128 | +0.0% | 21.847 → 18.609 | 1.17× | 0.258 → 0.178 |
| gc | 202.90 → 206.48 | +1.8% | 45568 → 45568 | +0.0% | 33.198 → 34.013 | 0.98× | 0.450 → 0.522 |
| inspect | 165.23 → 167.23 | +1.2% | 43008 → 43008 | +0.0% | 6.086 → 6.072 | 1.00× | 0.064 → 0.054 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

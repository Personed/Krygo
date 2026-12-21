# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T01:13:13+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 5.39 → 5.43 | +0.7% | 2560 → 2560 | +0.0% | 13.266 → 13.235 | 1.00× | 0.066 → 0.065 |
| fib | 5.30 → 5.34 | +0.9% | 2048 → 2048 | +0.0% | 10.937 → 10.972 | 1.00× | 0.057 → 0.053 |
| primes | 5.41 → 5.38 | -0.5% | 2560 → 2560 | +0.0% | 63.778 → 63.727 | 1.00× | 0.178 → 0.150 |
| calls | 5.30 → 5.40 | +1.9% | 2560 → 2560 | +0.0% | 9.432 → 9.426 | 1.00× | 0.060 → 0.075 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

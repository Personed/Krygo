# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T02:09:12+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 5.90 → 5.96 | +1.0% | 2560 → 2560 | +0.0% | 14.539 → 14.666 | 0.99× | 0.406 → 0.230 |
| fib | 5.74 → 5.84 | +1.7% | 2048 → 2048 | +0.0% | 11.926 → 12.069 | 0.99× | 0.172 → 0.198 |
| primes | 6.02 → 6.03 | +0.2% | 2560 → 2560 | +0.0% | 70.809 → 70.831 | 1.00× | 0.566 → 0.549 |
| calls | 5.86 → 5.88 | +0.4% | 2560 → 2560 | +0.0% | 10.330 → 10.210 | 1.01× | 0.154 → 0.120 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

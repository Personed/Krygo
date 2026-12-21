# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T02:25:51+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 3.81 → 4.05 | +6.3% | 33298 → 33298 | +0.0% | 18.271 → 19.715 | 0.93× | 1.562 → 1.659 |
| fib | 4.33 → 5.13 | +18.5% | 33298 → 33298 | +0.0% | 11.394 → 11.898 | 0.96× | 0.982 → 1.384 |
| primes | 4.43 → 3.92 | -11.6% | 33298 → 33298 | +0.0% | 54.654 → 57.185 | 0.96× | 5.206 → 4.410 |
| calls | 5.83 → 7.00 | +20.1% | 33298 → 33298 | +0.0% | 10.581 → 8.880 | 1.19× | 2.262 → 0.468 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

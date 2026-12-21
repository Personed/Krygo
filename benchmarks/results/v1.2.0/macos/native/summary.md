# Native executable comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-21T01:13:45+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 2.73 → 2.79 | +2.1% | 33298 → 33298 | +0.0% | 16.495 → 16.647 | 0.99× | 2.466 → 2.484 |
| fib | 3.56 → 3.28 | -7.7% | 33298 → 33298 | +0.0% | 9.161 → 9.315 | 0.98× | 2.634 → 2.547 |
| primes | 3.77 → 4.03 | +6.9% | 33298 → 33298 | +0.0% | 48.844 → 50.673 | 0.96× | 8.202 → 9.694 |
| calls | 5.56 → 5.25 | -5.5% | 33298 → 33298 | +0.0% | 13.468 → 13.202 | 1.02× | 2.343 → 1.736 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

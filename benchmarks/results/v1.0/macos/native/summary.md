# Native executable comparison

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T08:11:37+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 3.20 → 2.97 | -7.0% | 33298 → 33298 | +0.0% | 14.023 → 13.955 | 1.00× | 0.271 → 0.357 |
| fib | 3.50 → 3.27 | -6.4% | 33298 → 33298 | +0.0% | 7.272 → 7.375 | 0.99× | 0.390 → 0.457 |
| primes | 3.30 → 3.60 | +9.2% | 33298 → 33298 | +0.0% | 38.285 → 37.961 | 1.01× | 0.669 → 0.752 |
| calls | 4.00 → 4.07 | +1.8% | 33298 → 33298 | +0.0% | 7.908 → 7.923 | 1.00× | 0.214 → 0.276 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

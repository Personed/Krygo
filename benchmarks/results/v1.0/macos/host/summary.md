# C11 backend comparison

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T08:11:37+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 76.16 → 76.81 | +0.9% | 33704 → 33704 | +0.0% | 14.825 → 14.919 | 0.99× | 0.451 → 0.435 |
| fib | 73.24 → 74.29 | +1.4% | 33704 → 33704 | +0.0% | 8.188 → 8.081 | 1.01× | 0.170 → 0.261 |
| primes | 79.88 → 82.16 | +2.9% | 33704 → 33704 | +0.0% | 38.908 → 39.008 | 1.00× | 2.075 → 2.114 |
| laps | 141.18 → 125.58 | -11.1% | 50776 → 50776 | +0.0% | 14.441 → 14.482 | 1.00× | 0.146 → 0.271 |
| utf8 | 168.74 → 183.21 | +8.6% | 67144 → 67144 | +0.0% | 21.285 → 21.051 | 1.01× | 2.463 → 1.752 |
| list | 96.81 → 101.23 | +4.6% | 50488 → 50488 | +0.0% | 1.983 → 1.974 | 1.00× | 0.032 → 0.031 |
| map | 107.52 → 111.81 | +4.0% | 50568 → 50568 | +0.0% | 3.240 → 3.128 | 1.04× | 0.451 → 0.486 |
| strings | 163.86 → 162.94 | -0.6% | 50600 → 50600 | +0.0% | 15.112 → 15.038 | 1.00× | 2.264 → 2.601 |
| gc | 110.71 → 108.29 | -2.2% | 50488 → 50488 | +0.0% | 13.364 → 13.547 | 0.99× | 0.538 → 0.637 |
| inspect | 94.99 → 94.41 | -0.6% | 50488 → 50488 | +0.0% | 2.198 → 2.176 | 1.01× | 0.154 → 0.104 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

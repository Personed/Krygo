# C11 backend comparison

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T16:33:51+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 70.90 → 74.00 | +4.4% | 33704 → 33704 | +0.0% | 13.477 → 13.451 | 1.00× | 0.259 → 0.174 |
| fib | 68.74 → 67.18 | -2.3% | 33704 → 33704 | +0.0% | 7.148 → 7.041 | 1.02× | 0.152 → 0.101 |
| primes | 71.26 → 75.21 | +5.5% | 33704 → 33704 | +0.0% | 35.636 → 38.380 | 0.93× | 1.659 → 2.432 |
| laps | 128.50 → 129.97 | +1.1% | 50776 → 50776 | +0.0% | 12.265 → 12.294 | 1.00× | 0.201 → 0.192 |
| utf8 | 182.12 → 181.16 | -0.5% | 67144 → 67144 | +0.0% | 20.439 → 20.019 | 1.02× | 0.936 → 0.801 |
| list | 100.70 → 100.93 | +0.2% | 50488 → 50488 | +0.0% | 2.131 → 2.121 | 1.00× | 0.062 → 0.050 |
| map | 109.03 → 115.40 | +5.8% | 50568 → 50568 | +0.0% | 2.849 → 2.909 | 0.98× | 0.055 → 0.128 |
| strings | 164.85 → 161.03 | -2.3% | 50600 → 50600 | +0.0% | 13.674 → 13.386 | 1.02× | 1.325 → 0.857 |
| gc | 109.31 → 126.19 | +15.4% | 50488 → 50488 | +0.0% | 12.655 → 12.734 | 0.99× | 0.359 → 0.763 |
| inspect | 89.41 → 90.32 | +1.0% | 50488 → 50488 | +0.0% | 1.929 → 1.916 | 1.01× | 0.027 → 0.025 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

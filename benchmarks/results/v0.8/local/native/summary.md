# Native executable comparison

Baseline `42ff6c336aa3281dceb100081fc834e57d224cbc`

Candidate `d25ba627af77706d27b144d5dbadb778f854d0aa`

AMD EPYC 9V74 80-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T19:55:48+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.0 (0ef1bc386 2026-11-09) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 12 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.29 → 1.19 | -7.5% | 939 → 930 | -1.0% | 16.407 → 16.143 | 1.02× | 0.200 → 0.235 |
| fib | 1.25 → 1.77 | +41.5% | 653 → 653 | +0.0% | 10.584 → 10.578 | 1.00× | 0.254 → 0.277 |
| primes | 1.08 → 1.18 | +8.6% | 980 → 970 | -1.0% | 74.524 → 74.523 | 1.00× | 2.208 → 1.802 |
| calls | 1.25 → 1.29 | +2.9% | 739 → 772 | +4.5% | 17.288 → 8.156 | 2.12× | 0.240 → 0.132 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

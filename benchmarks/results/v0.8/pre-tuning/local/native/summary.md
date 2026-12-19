# Native executable comparison

Baseline `42ff6c336aa3281dceb100081fc834e57d224cbc`

Candidate `2080dcdd0edc5120f0a7c18d4433ac676ba8d0aa`

AMD EPYC 9V74 80-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T19:51:21+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.0 (0ef1bc386 2026-11-09) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 12 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.57 → 1.11 | -29.0% | 939 → 939 | +0.0% | 16.491 → 16.494 | 1.00× | 0.461 → 0.415 |
| fib | 1.16 → 1.14 | -2.2% | 653 → 653 | +0.0% | 10.414 → 10.314 | 1.01× | 0.192 → 0.204 |
| primes | 2.20 → 1.25 | -43.4% | 980 → 980 | +0.0% | 73.233 → 73.512 | 1.00× | 1.462 → 1.614 |
| calls | 1.18 → 1.17 | -0.3% | 739 → 787 | +6.5% | 17.217 → 8.079 | 2.13× | 0.301 → 0.108 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

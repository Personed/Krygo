# C11 backend comparison

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T16:33:53+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 59.37 → 59.09 | -0.5% | 14464 → 14464 | +0.0% | 13.199 → 13.240 | 1.00× | 0.030 → 0.044 |
| fib | 55.01 → 54.43 | -1.0% | 14464 → 14464 | +0.0% | 7.743 → 7.746 | 1.00× | 0.014 → 0.013 |
| primes | 64.36 → 64.96 | +0.9% | 14464 → 14464 | +0.0% | 66.694 → 66.672 | 1.00× | 0.082 → 0.103 |
| laps | 185.80 → 186.56 | +0.4% | 18816 → 18816 | +0.0% | 13.171 → 13.090 | 1.01× | 0.075 → 0.092 |
| utf8 | 248.95 → 249.90 | +0.4% | 35584 → 35584 | +0.0% | 22.799 → 22.637 | 1.01× | 0.247 → 0.143 |
| list | 135.49 → 136.11 | +0.5% | 18568 → 18568 | +0.0% | 0.992 → 0.992 | 1.00× | 0.009 → 0.011 |
| map | 172.16 → 172.94 | +0.5% | 18568 → 18568 | +0.0% | 2.053 → 2.059 | 1.00× | 0.010 → 0.018 |
| strings | 202.14 → 201.73 | -0.2% | 19456 → 19456 | +0.0% | 16.186 → 16.060 | 1.01× | 0.054 → 0.104 |
| gc | 156.49 → 154.90 | -1.0% | 18568 → 18568 | +0.0% | 25.585 → 25.594 | 1.00× | 0.327 → 0.301 |
| inspect | 115.23 → 115.10 | -0.1% | 14472 → 14472 | +0.0% | 0.872 → 0.875 | 1.00× | 0.012 → 0.010 |

## Separate allocation runs

Counts cover calls to malloc, calloc and realloc from generated code. Requested bytes are cumulative. Peak bytes refer to the managed heap. Both compilers finished with zero live managed bytes.

| Case | Calls | Requested bytes | Peak bytes | Collections |
| --- | ---: | ---: | ---: | ---: |
| race | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| fib | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| primes | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| laps | 3,703 → 3,703 | 226,251 → 226,251 | 66,180 → 66,180 | 381 → 381 |
| utf8 | 1,058 → 1,058 | 66,233 → 66,233 | 66,170 → 66,170 | 642 → 642 |
| list | 45 → 45 | 703,344 → 703,344 | 218,544 → 218,544 | 7 → 7 |
| map | 40 → 40 | 332,384 → 332,384 | 116,976 → 116,976 | 4 → 4 |
| strings | 3,704 → 3,704 | 1,248,115 → 1,248,115 | 67,611 → 67,611 | 811 → 811 |
| gc | 6,809 → 6,809 | 738,448 → 738,448 | 165,568 → 165,568 | 386 → 386 |
| inspect | 44 → 44 | 637,760 → 637,760 | 218,544 → 218,544 | 6 → 6 |

## Block reuse

The reserved peak includes cached blocks. An older compiler without a cache uses its managed peak. Reuse counts refer to the candidate.

| Case | Reserved peak bytes | Blocks reused | Cached bytes at exit |
| --- | ---: | ---: | ---: |
| race | 0 → 0 | 0 | 0 |
| fib | 0 → 0 | 0 | 0 |
| primes | 0 → 0 | 0 | 0 |
| laps | 66,792 → 66,792 | 396,298 | 0 |
| utf8 | 66,170 → 66,170 | 673,943 | 0 |
| list | 218,544 → 218,544 | 0 | 0 |
| map | 116,976 → 116,976 | 0 | 0 |
| strings | 69,629 → 69,629 | 156,300 | 0 |
| gc | 166,624 → 166,624 | 493,526 | 0 |
| inspect | 218,544 → 218,544 | 0 | 0 |

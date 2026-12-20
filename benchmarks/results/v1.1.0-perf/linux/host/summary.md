# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T22:09:57+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 62.34 → 62.33 | -0.0% | 14464 → 14464 | +0.0% | 13.308 → 13.278 | 1.00× | 0.060 → 0.033 |
| fib | 56.81 → 56.38 | -0.7% | 14464 → 14464 | +0.0% | 7.771 → 7.784 | 1.00× | 0.017 → 0.018 |
| primes | 64.70 → 65.12 | +0.6% | 14464 → 14464 | +0.0% | 66.686 → 66.706 | 1.00× | 0.053 → 0.036 |
| laps | 188.11 → 188.17 | +0.0% | 18816 → 18816 | +0.0% | 13.155 → 13.075 | 1.01× | 0.064 → 0.092 |
| utf8 | 250.06 → 250.73 | +0.3% | 35584 → 35584 | +0.0% | 22.788 → 22.891 | 1.00× | 0.183 → 0.137 |
| list | 137.26 → 137.56 | +0.2% | 18568 → 18568 | +0.0% | 1.018 → 1.020 | 1.00× | 0.007 → 0.006 |
| map | 174.66 → 174.13 | -0.3% | 18568 → 18568 | +0.0% | 2.073 → 2.074 | 1.00× | 0.014 → 0.011 |
| strings | 204.23 → 205.65 | +0.7% | 19456 → 19456 | +0.0% | 16.109 → 16.140 | 1.00× | 0.074 → 0.088 |
| gc | 155.24 → 155.49 | +0.2% | 18568 → 18568 | +0.0% | 25.931 → 25.870 | 1.00× | 0.129 → 0.161 |
| inspect | 115.15 → 115.85 | +0.6% | 14472 → 14472 | +0.0% | 0.873 → 0.881 | 0.99× | 0.012 → 0.007 |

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

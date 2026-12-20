# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T22:02:44+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 50.91 → 51.05 | +0.3% | 14464 → 14464 | +0.0% | 10.791 → 10.809 | 1.00× | 0.012 → 0.015 |
| fib | 46.94 → 46.48 | -1.0% | 14464 → 14464 | +0.0% | 6.652 → 6.647 | 1.00× | 0.022 → 0.016 |
| primes | 54.07 → 53.99 | -0.1% | 14464 → 14464 | +0.0% | 58.671 → 58.649 | 1.00× | 0.053 → 0.055 |
| laps | 160.82 → 152.86 | -5.0% | 18816 → 18816 | +0.0% | 10.252 → 10.270 | 1.00× | 0.044 → 0.054 |
| utf8 | 201.70 → 201.76 | +0.0% | 35584 → 35584 | +0.0% | 20.030 → 19.951 | 1.00× | 0.132 → 0.100 |
| list | 111.30 → 111.29 | -0.0% | 18568 → 18568 | +0.0% | 0.847 → 0.846 | 1.00× | 0.007 → 0.009 |
| map | 141.88 → 142.33 | +0.3% | 18568 → 18568 | +0.0% | 1.420 → 1.412 | 1.01× | 0.014 → 0.015 |
| strings | 164.52 → 164.56 | +0.0% | 19456 → 19456 | +0.0% | 13.919 → 13.932 | 1.00× | 0.081 → 0.080 |
| gc | 127.81 → 126.88 | -0.7% | 18568 → 18568 | +0.0% | 22.930 → 22.908 | 1.00× | 0.076 → 0.093 |
| inspect | 93.31 → 93.17 | -0.2% | 14472 → 14472 | +0.0% | 0.741 → 0.739 | 1.00× | 0.011 → 0.008 |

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

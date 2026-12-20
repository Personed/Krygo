# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:01:05+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 61.62 → 61.49 | -0.2% | 14464 → 14464 | +0.0% | 13.287 → 13.308 | 1.00× | 0.056 → 0.078 |
| fib | 56.25 → 56.18 | -0.1% | 14464 → 14464 | +0.0% | 7.761 → 7.772 | 1.00× | 0.028 → 0.043 |
| primes | 66.07 → 65.37 | -1.1% | 14464 → 14464 | +0.0% | 66.718 → 66.747 | 1.00× | 0.089 → 0.154 |
| laps | 189.23 → 189.66 | +0.2% | 18816 → 18816 | +0.0% | 13.300 → 13.277 | 1.00× | 0.155 → 0.077 |
| utf8 | 251.43 → 252.70 | +0.5% | 35584 → 35584 | +0.0% | 22.925 → 22.766 | 1.01× | 0.263 → 0.114 |
| list | 138.77 → 139.69 | +0.7% | 18568 → 18568 | +0.0% | 1.026 → 1.020 | 1.01× | 0.007 → 0.008 |
| map | 177.29 → 176.63 | -0.4% | 18568 → 18568 | +0.0% | 2.123 → 2.123 | 1.00× | 0.021 → 0.022 |
| strings | 206.33 → 206.73 | +0.2% | 19456 → 19456 | +0.0% | 16.229 → 16.267 | 1.00× | 0.078 → 0.085 |
| gc | 158.79 → 157.83 | -0.6% | 18568 → 18568 | +0.0% | 25.926 → 25.896 | 1.00× | 0.196 → 0.293 |
| inspect | 116.01 → 116.40 | +0.3% | 14472 → 14472 | +0.0% | 0.903 → 0.906 | 1.00× | 0.011 → 0.012 |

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

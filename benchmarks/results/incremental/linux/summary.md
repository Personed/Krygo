# C11 backend comparison

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `f927e329963c0e883a61a2e38f25339d46456ee7`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T21:38:00+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 50.80 → 51.03 | +0.5% | 14464 → 14464 | +0.0% | 10.788 → 10.779 | 1.00× | 0.016 → 0.009 |
| fib | 47.15 → 47.63 | +1.0% | 14464 → 14464 | +0.0% | 6.697 → 6.679 | 1.00× | 0.011 → 0.011 |
| primes | 53.79 → 53.78 | -0.0% | 14464 → 14464 | +0.0% | 58.655 → 58.654 | 1.00× | 0.029 → 0.051 |
| laps | 148.44 → 147.49 | -0.6% | 18816 → 18816 | +0.0% | 11.526 → 11.500 | 1.00× | 0.063 → 0.054 |
| utf8 | 198.09 → 198.39 | +0.2% | 35584 → 35584 | +0.0% | 21.740 → 21.740 | 1.00× | 0.079 → 0.106 |
| list | 112.98 → 112.99 | +0.0% | 18568 → 18568 | +0.0% | 0.863 → 0.855 | 1.01× | 0.011 → 0.012 |
| map | 141.18 → 140.76 | -0.3% | 18568 → 18568 | +0.0% | 1.404 → 1.404 | 1.00× | 0.012 → 0.012 |
| strings | 163.96 → 164.00 | +0.0% | 19456 → 19456 | +0.0% | 13.948 → 14.021 | 0.99× | 0.128 → 0.103 |
| gc | 128.25 → 129.06 | +0.6% | 18568 → 18568 | +0.0% | 23.013 → 22.967 | 1.00× | 0.141 → 0.087 |
| inspect | 94.24 → 94.82 | +0.6% | 14472 → 14472 | +0.0% | 0.734 → 0.735 | 1.00× | 0.012 → 0.010 |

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

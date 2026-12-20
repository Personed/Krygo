# C11 backend comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T18:15:25+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 43.54 → 43.43 | -0.3% | 14464 → 14464 | +0.0% | 10.010 → 9.989 | 1.00× | 0.082 → 0.175 |
| fib | 38.87 → 39.16 | +0.8% | 14464 → 14464 | +0.0% | 5.101 → 5.110 | 1.00× | 0.019 → 0.016 |
| primes | 42.27 → 43.19 | +2.2% | 14464 → 14464 | +0.0% | 48.881 → 49.485 | 0.99× | 0.992 → 0.687 |
| laps | 124.71 → 122.64 | -1.7% | 18816 → 18816 | +0.0% | 6.915 → 6.888 | 1.00× | 0.041 → 0.029 |
| utf8 | 159.87 → 158.89 | -0.6% | 35584 → 35584 | +0.0% | 12.357 → 12.347 | 1.00× | 0.094 → 0.080 |
| list | 89.28 → 89.36 | +0.1% | 18568 → 18568 | +0.0% | 0.719 → 0.715 | 1.01× | 0.010 → 0.008 |
| map | 111.38 → 111.67 | +0.3% | 18568 → 18568 | +0.0% | 1.162 → 1.163 | 1.00× | 0.011 → 0.010 |
| strings | 133.26 → 132.95 | -0.2% | 19456 → 19456 | +0.0% | 9.399 → 9.402 | 1.00× | 0.056 → 0.068 |
| gc | 100.53 → 100.43 | -0.1% | 18568 → 18568 | +0.0% | 14.906 → 14.809 | 1.01× | 0.139 → 0.107 |
| inspect | 72.82 → 72.71 | -0.2% | 14472 → 14472 | +0.0% | 0.648 → 0.648 | 1.00× | 0.010 → 0.013 |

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

# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:53:16+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 63.48 → 63.38 | -0.2% | 14464 → 14464 | +0.0% | 13.951 → 13.939 | 1.00× | 0.019 → 0.017 |
| fib | 57.88 → 58.17 | +0.5% | 14464 → 14464 | +0.0% | 8.622 → 8.631 | 1.00× | 0.018 → 0.014 |
| primes | 66.63 → 66.74 | +0.2% | 14464 → 14464 | +0.0% | 75.528 → 75.530 | 1.00× | 0.054 → 0.033 |
| laps | 194.26 → 193.93 | -0.2% | 18816 → 18816 | +0.0% | 13.155 → 13.147 | 1.00× | 0.077 → 0.035 |
| utf8 | 256.98 → 257.32 | +0.1% | 35584 → 35584 | +0.0% | 25.796 → 25.704 | 1.00× | 0.141 → 0.124 |
| list | 141.74 → 141.76 | +0.0% | 18568 → 18568 | +0.0% | 1.077 → 1.085 | 0.99× | 0.008 → 0.011 |
| map | 179.01 → 179.42 | +0.2% | 18568 → 18568 | +0.0% | 1.787 → 1.791 | 1.00× | 0.018 → 0.012 |
| strings | 209.93 → 209.57 | -0.2% | 19456 → 19456 | +0.0% | 17.145 → 16.999 | 1.01× | 0.088 → 0.056 |
| gc | 160.35 → 160.48 | +0.1% | 18568 → 18568 | +0.0% | 29.621 → 29.683 | 1.00× | 0.141 → 0.109 |
| inspect | 117.70 → 117.62 | -0.1% | 14472 → 14472 | +0.0% | 0.938 → 0.937 | 1.00× | 0.010 → 0.011 |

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

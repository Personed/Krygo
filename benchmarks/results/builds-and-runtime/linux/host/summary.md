# C11 backend comparison

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T22:10:40+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 43.35 → 43.01 | -0.8% | 14464 → 14464 | +0.0% | 10.218 → 10.199 | 1.00× | 0.078 → 0.132 |
| fib | 40.31 → 39.35 | -2.4% | 14464 → 14464 | +0.0% | 5.142 → 5.147 | 1.00× | 0.014 → 0.012 |
| primes | 43.06 → 43.21 | +0.3% | 14464 → 14464 | +0.0% | 48.913 → 48.960 | 1.00× | 0.963 → 1.004 |
| laps | 121.72 → 125.52 | +3.1% | 18816 → 18816 | +0.0% | 7.911 → 7.066 | 1.12× | 0.198 → 0.173 |
| utf8 | 161.15 → 170.06 | +5.5% | 35584 → 35584 | +0.0% | 13.653 → 12.942 | 1.05× | 0.081 → 0.076 |
| list | 90.38 → 92.32 | +2.2% | 18568 → 18568 | +0.0% | 0.729 → 0.736 | 0.99× | 0.016 → 0.009 |
| map | 115.50 → 114.18 | -1.1% | 18568 → 18568 | +0.0% | 1.136 → 1.138 | 1.00× | 0.008 → 0.007 |
| strings | 135.96 → 135.43 | -0.4% | 19456 → 19456 | +0.0% | 9.842 → 9.805 | 1.00× | 0.130 → 0.100 |
| gc | 107.54 → 107.02 | -0.5% | 18568 → 18568 | +0.0% | 15.573 → 15.677 | 0.99× | 0.178 → 0.160 |
| inspect | 76.30 → 77.35 | +1.4% | 14472 → 14472 | +0.0% | 0.647 → 0.643 | 1.01× | 0.009 → 0.015 |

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

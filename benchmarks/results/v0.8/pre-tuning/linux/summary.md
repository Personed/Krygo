# C11 backend comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `1003163a74ffe7251060f540dcaefecea906b76b`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T19:51:48+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 43.40 → 43.93 | +1.2% | 14464 → 14464 | +0.0% | 10.353 → 10.399 | 1.00× | 0.077 → 0.058 |
| fib | 44.39 → 44.00 | -0.9% | 14464 → 14464 | +0.0% | 5.611 → 5.665 | 0.99× | 0.061 → 0.074 |
| primes | 51.49 → 51.44 | -0.1% | 14464 → 14464 | +0.0% | 53.592 → 53.487 | 1.00× | 0.725 → 0.538 |
| laps | 132.57 → 133.56 | +0.7% | 18816 → 18816 | +0.0% | 8.862 → 8.776 | 1.01× | 0.037 → 0.054 |
| utf8 | 194.78 → 192.08 | -1.4% | 35584 → 35584 | +0.0% | 16.119 → 15.384 | 1.05× | 0.310 → 0.313 |
| list | 108.83 → 107.42 | -1.3% | 18568 → 18568 | +0.0% | 0.864 → 0.837 | 1.03× | 0.011 → 0.011 |
| map | 140.06 → 138.43 | -1.2% | 18568 → 18568 | +0.0% | 2.257 → 1.327 | 1.70× | 0.018 → 0.014 |
| strings | 153.48 → 152.39 | -0.7% | 19456 → 19456 | +0.0% | 11.599 → 10.818 | 1.07× | 0.168 → 0.127 |
| gc | 116.82 → 116.14 | -0.6% | 18568 → 18568 | +0.0% | 17.784 → 17.677 | 1.01× | 0.170 → 0.278 |
| inspect | 93.29 → 89.00 | -4.6% | 14472 → 14472 | +0.0% | 5.823 → 0.760 | 7.66× | 0.053 → 0.010 |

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
| inspect | 4,097 → 44 | 134,643,760 → 637,760 | 261,984 → 218,544 | 1,028 → 6 |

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
| inspect | 261,984 → 218,544 | 0 | 0 |

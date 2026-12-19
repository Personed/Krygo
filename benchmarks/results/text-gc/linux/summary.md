# C11 backend comparison

Baseline `7211ac38744e9ca78104b54a83d6c1787030acfa`

Candidate `e61e9c669a50d9d9d1543ef153bd9f42d36b63e2`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T19:22:06+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 58.52 → 46.13 | -21.2% | 14464 → 14464 | +0.0% | 10.106 → 10.313 | 0.98× | 0.071 → 0.088 |
| fib | 54.77 → 41.49 | -24.2% | 14464 → 14464 | +0.0% | 5.515 → 5.481 | 1.01× | 0.080 → 0.103 |
| primes | 59.62 → 47.46 | -20.4% | 14464 → 14464 | +0.0% | 50.541 → 50.344 | 1.00× | 0.677 → 0.713 |
| laps | 126.77 → 120.89 | -4.6% | 18816 → 18816 | +0.0% | 12.986 → 7.957 | 1.63× | 0.166 → 0.064 |
| utf8 | 181.14 → 172.59 | -4.7% | 35584 → 35584 | +0.0% | 26.505 → 14.148 | 1.87× | 0.453 → 0.178 |
| list | 103.83 → 96.83 | -6.7% | 18568 → 18568 | +0.0% | 0.717 → 0.757 | 0.95× | 0.007 → 0.013 |
| map | 142.64 → 118.61 | -16.8% | 18568 → 18568 | +0.0% | 2.305 → 1.961 | 1.18× | 0.053 → 0.024 |
| strings | 145.95 → 138.49 | -5.1% | 19456 → 19456 | +0.0% | 34.667 → 10.941 | 3.17× | 0.457 → 0.316 |
| gc | 109.50 → 109.24 | -0.2% | 18568 → 18568 | +0.0% | 19.822 → 15.592 | 1.27× | 0.198 → 0.149 |

## Separate allocation runs

Counts cover calls to malloc, calloc and realloc from generated code. Requested bytes are cumulative. Peak bytes refer to the managed heap. Both compilers finished with zero live managed bytes.

| Case | Calls | Requested bytes | Peak bytes | Collections |
| --- | ---: | ---: | ---: | ---: |
| race | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| fib | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| primes | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| laps | 400,001 → 3,703 | 25,066,715 → 226,251 | 66,180 → 66,180 | 381 → 381 |
| utf8 | 925,001 → 1,058 | 55,175,112 → 66,233 | 66,522 → 66,170 | 762 → 642 |
| list | 45 → 45 | 703,344 → 703,344 | 218,544 → 218,544 | 7 → 7 |
| map | 40 → 40 | 332,384 → 332,384 | 116,976 → 116,976 | 4 → 4 |
| strings | 240,005 → 3,704 | 61,614,280 → 1,248,115 | 67,531 → 67,611 | 925 → 811 |
| gc | 500,335 → 6,809 | 44,168,736 → 738,448 | 165,568 → 165,568 | 386 → 386 |

## Block reuse

The reserved peak includes cached blocks. An older compiler without a cache uses its managed peak. Reuse counts refer to the candidate.

| Case | Reserved peak bytes | Blocks reused | Cached bytes at exit |
| --- | ---: | ---: | ---: |
| race | 0 → 0 | 0 | 0 |
| fib | 0 → 0 | 0 | 0 |
| primes | 0 → 0 | 0 | 0 |
| laps | 66,180 → 66,792 | 396,298 | 0 |
| utf8 | 66,522 → 66,170 | 673,943 | 0 |
| list | 218,544 → 218,544 | 0 | 0 |
| map | 116,976 → 116,976 | 0 | 0 |
| strings | 67,531 → 69,629 | 156,300 | 0 |
| gc | 165,568 → 166,624 | 493,526 | 0 |

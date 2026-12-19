# C11 backend comparison

Baseline `42ff6c336aa3281dceb100081fc834e57d224cbc`

Candidate `d25ba627af77706d27b144d5dbadb778f854d0aa`

AMD EPYC 9V74 80-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T19:55:48+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.0 (0ef1bc386 2026-11-09) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 12 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 54.17 → 55.64 | +2.7% | 14504 → 14504 | +0.0% | 11.298 → 11.356 | 0.99× | 0.204 → 0.251 |
| fib | 47.71 → 47.37 | -0.7% | 14504 → 14504 | +0.0% | 6.822 → 6.886 | 0.99× | 0.369 → 0.526 |
| primes | 53.95 → 53.88 | -0.1% | 14504 → 14504 | +0.0% | 60.595 → 60.769 | 1.00× | 0.912 → 1.152 |
| laps | 146.28 → 149.01 | +1.9% | 18944 → 18944 | +0.0% | 13.967 → 13.401 | 1.04× | 0.319 → 0.549 |
| utf8 | 206.77 → 202.79 | -1.9% | 31584 → 31584 | +0.0% | 23.672 → 23.156 | 1.02× | 0.480 → 0.495 |
| list | 114.25 → 110.14 | -3.6% | 14536 → 14536 | +0.0% | 1.032 → 0.999 | 1.03× | 0.081 → 0.060 |
| map | 137.09 → 135.02 | -1.5% | 18648 → 18648 | +0.0% | 1.933 → 1.382 | 1.40× | 0.032 → 0.018 |
| strings | 163.57 → 161.96 | -1.0% | 19552 → 19552 | +0.0% | 16.864 → 15.442 | 1.09× | 0.619 → 0.392 |
| gc | 124.03 → 125.36 | +1.1% | 18632 → 18632 | +0.0% | 27.209 → 28.430 | 0.96× | 0.677 → 0.715 |
| inspect | 94.52 → 91.22 | -3.5% | 14536 → 14536 | +0.0% | 7.749 → 0.816 | 9.50× | 0.085 → 0.019 |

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

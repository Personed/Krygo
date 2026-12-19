# C11 backend comparison

Baseline `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Candidate `8227553625314ed1c688273b020b76421855ddcc`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T19:58:39+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 54.28 → 52.48 | -3.3% | 14464 → 14464 | +0.0% | 10.850 → 10.849 | 1.00× | 0.020 → 0.034 |
| fib | 47.52 → 47.59 | +0.1% | 14464 → 14464 | +0.0% | 6.692 → 6.690 | 1.00× | 0.009 → 0.006 |
| primes | 54.30 → 54.22 | -0.2% | 14464 → 14464 | +0.0% | 58.695 → 58.654 | 1.00× | 0.056 → 0.065 |
| laps | 152.17 → 151.43 | -0.5% | 18816 → 18816 | +0.0% | 11.638 → 11.621 | 1.00× | 0.072 → 0.065 |
| utf8 | 204.65 → 203.74 | -0.4% | 35584 → 35584 | +0.0% | 21.836 → 21.665 | 1.01× | 0.110 → 0.065 |
| list | 115.14 → 112.74 | -2.1% | 18568 → 18568 | +0.0% | 0.880 → 0.840 | 1.05× | 0.011 → 0.013 |
| map | 145.07 → 142.71 | -1.6% | 18568 → 18568 | +0.0% | 1.921 → 1.407 | 1.36× | 0.016 → 0.013 |
| strings | 167.60 → 166.32 | -0.8% | 19456 → 19456 | +0.0% | 14.997 → 13.889 | 1.08× | 0.062 → 0.098 |
| gc | 127.91 → 127.44 | -0.4% | 18568 → 18568 | +0.0% | 21.876 → 22.996 | 0.95× | 0.051 → 0.094 |
| inspect | 98.15 → 94.36 | -3.9% | 14472 → 14472 | +0.0% | 6.924 → 0.743 | 9.32× | 0.014 → 0.012 |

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

# C11 backend comparison

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-19T21:03:00+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 41.37 → 41.33 | -0.1% | 14464 → 14464 | +0.0% | 11.999 → 11.993 | 1.00× | 0.044 → 0.019 |
| fib | 37.96 → 38.12 | +0.4% | 14464 → 14464 | +0.0% | 5.515 → 5.500 | 1.00× | 0.023 → 0.016 |
| primes | 43.39 → 43.26 | -0.3% | 14464 → 14464 | +0.0% | 55.993 → 55.971 | 1.00× | 0.082 → 0.052 |
| laps | 130.68 → 130.67 | -0.0% | 18816 → 18816 | +0.0% | 10.336 → 10.351 | 1.00× | 0.023 → 0.011 |
| utf8 | 182.69 → 181.99 | -0.4% | 35584 → 35584 | +0.0% | 17.732 → 17.754 | 1.00× | 0.057 → 0.088 |
| list | 99.39 → 99.70 | +0.3% | 18568 → 18568 | +0.0% | 0.705 → 0.709 | 0.99× | 0.012 → 0.012 |
| map | 127.07 → 126.91 | -0.1% | 18568 → 18568 | +0.0% | 2.472 → 2.463 | 1.00× | 0.020 → 0.012 |
| strings | 149.09 → 149.27 | +0.1% | 19456 → 19456 | +0.0% | 11.533 → 11.482 | 1.00× | 0.085 → 0.067 |
| gc | 113.82 → 113.79 | -0.0% | 18568 → 18568 | +0.0% | 19.274 → 19.279 | 1.00× | 0.058 → 0.062 |
| inspect | 81.50 → 80.81 | -0.9% | 14472 → 14472 | +0.0% | 0.610 → 0.600 | 1.02× | 0.022 → 0.009 |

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

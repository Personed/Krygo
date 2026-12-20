# C11 backend comparison

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

Intel(R) Xeon(R) 6973P-C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T08:10:43+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 37.06 → 37.33 | +0.7% | 14464 → 14464 | +0.0% | 11.051 → 11.022 | 1.00× | 0.017 → 0.019 |
| fib | 39.58 → 39.73 | +0.4% | 14464 → 14464 | +0.0% | 5.945 → 5.929 | 1.00× | 0.015 → 0.015 |
| primes | 47.28 → 47.53 | +0.5% | 14464 → 14464 | +0.0% | 60.354 → 60.323 | 1.00× | 0.190 → 0.167 |
| laps | 129.80 → 129.23 | -0.4% | 18816 → 18816 | +0.0% | 8.917 → 8.808 | 1.01× | 0.206 → 0.101 |
| utf8 | 170.98 → 173.12 | +1.2% | 35584 → 35584 | +0.0% | 15.532 → 15.565 | 1.00× | 0.086 → 0.096 |
| list | 90.28 → 90.93 | +0.7% | 18568 → 18568 | +0.0% | 0.664 → 0.661 | 1.01× | 0.011 → 0.015 |
| map | 118.52 → 117.32 | -1.0% | 18568 → 18568 | +0.0% | 1.519 → 1.533 | 0.99× | 0.016 → 0.009 |
| strings | 139.44 → 138.79 | -0.5% | 19456 → 19456 | +0.0% | 10.700 → 10.701 | 1.00× | 0.062 → 0.059 |
| gc | 104.91 → 104.07 | -0.8% | 18568 → 18568 | +0.0% | 20.009 → 20.108 | 1.00× | 0.784 → 1.846 |
| inspect | 74.27 → 74.77 | +0.7% | 14472 → 14472 | +0.0% | 0.572 → 0.564 | 1.01× | 0.008 → 0.004 |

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

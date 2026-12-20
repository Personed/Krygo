# C11 backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-20T17:36:53+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 39.92 → 40.15 | +0.6% | 14464 → 14464 | +0.0% | 11.881 → 11.886 | 1.00× | 0.014 → 0.013 |
| fib | 36.48 → 36.26 | -0.6% | 14464 → 14464 | +0.0% | 5.467 → 5.472 | 1.00× | 0.012 → 0.010 |
| primes | 41.40 → 41.61 | +0.5% | 14464 → 14464 | +0.0% | 55.715 → 55.743 | 1.00× | 0.066 → 0.070 |
| laps | 136.65 → 135.77 | -0.6% | 18816 → 18816 | +0.0% | 9.424 → 9.418 | 1.00× | 0.023 → 0.021 |
| utf8 | 185.57 → 184.04 | -0.8% | 35584 → 35584 | +0.0% | 16.663 → 16.690 | 1.00× | 0.048 → 0.060 |
| list | 99.14 → 98.44 | -0.7% | 18568 → 18568 | +0.0% | 0.714 → 0.710 | 1.01× | 0.015 → 0.010 |
| map | 126.57 → 126.24 | -0.3% | 18568 → 18568 | +0.0% | 2.462 → 2.461 | 1.00× | 0.010 → 0.008 |
| strings | 148.30 → 148.55 | +0.2% | 19456 → 19456 | +0.0% | 11.465 → 11.435 | 1.00× | 0.059 → 0.054 |
| gc | 111.05 → 111.27 | +0.2% | 18568 → 18568 | +0.0% | 19.100 → 19.098 | 1.00× | 0.034 → 0.012 |
| inspect | 79.21 → 79.13 | -0.1% | 14472 → 14472 | +0.0% | 0.614 → 0.613 | 1.00× | 0.014 → 0.009 |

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

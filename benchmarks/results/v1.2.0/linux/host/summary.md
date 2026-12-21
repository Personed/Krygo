# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-21T02:07:06+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 38.57 → 39.10 | +1.4% | 14464 → 14464 | +0.0% | 11.899 → 11.891 | 1.00× | 0.022 → 0.034 |
| fib | 35.32 → 35.71 | +1.1% | 14464 → 14464 | +0.0% | 5.462 → 5.463 | 1.00× | 0.012 → 0.010 |
| primes | 41.53 → 41.75 | +0.5% | 14464 → 14464 | +0.0% | 55.900 → 55.916 | 1.00× | 0.056 → 0.062 |
| laps | 136.27 → 137.01 | +0.5% | 18816 → 18816 | +0.0% | 9.450 → 9.422 | 1.00× | 0.032 → 0.036 |
| utf8 | 182.77 → 190.77 | +4.4% | 35584 → 35584 | +0.0% | 16.704 → 16.532 | 1.01× | 0.080 → 0.079 |
| list | 97.56 → 98.30 | +0.8% | 18568 → 18568 | +0.0% | 0.693 → 0.701 | 0.99× | 0.016 → 0.010 |
| map | 123.24 → 129.63 | +5.2% | 18568 → 18568 | +0.0% | 2.473 → 2.604 | 0.95× | 0.017 → 0.018 |
| strings | 147.07 → 153.71 | +4.5% | 19456 → 19456 | +0.0% | 11.503 → 9.842 | 1.17× | 0.049 → 0.060 |
| gc | 111.44 → 111.51 | +0.1% | 18568 → 18568 | +0.0% | 19.164 → 20.020 | 0.96× | 0.039 → 0.039 |
| inspect | 79.63 → 80.26 | +0.8% | 14472 → 14472 | +0.0% | 0.593 → 0.586 | 1.01× | 0.010 → 0.016 |

## Separate allocation runs

Counts cover calls to malloc, calloc and realloc from generated code. Requested bytes are cumulative. Peak bytes refer to the managed heap. Both compilers finished with zero live managed bytes.

| Case | Calls | Requested bytes | Peak bytes | Collections |
| --- | ---: | ---: | ---: | ---: |
| race | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| fib | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| primes | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| laps | 3,703 → 3,212 | 226,251 → 195,071 | 66,180 → 49,642 | 381 → 508 |
| utf8 | 1,058 → 5,481 | 66,233 → 329,679 | 66,170 → 49,778 | 642 → 855 |
| list | 45 → 45 | 703,344 → 703,344 | 218,544 → 203,136 | 7 → 9 |
| map | 40 → 40 | 332,384 → 332,384 | 116,976 → 111,296 | 4 → 5 |
| strings | 3,704 → 3,749 | 1,248,115 → 1,262,193 | 67,611 → 50,750 | 811 → 1,082 |
| gc | 6,809 → 10,445 | 738,448 → 1,058,416 | 165,568 → 125,264 | 386 → 602 |
| inspect | 44 → 44 | 637,760 → 637,760 | 218,544 → 173,216 | 6 → 8 |

## Block reuse

The reserved peak includes cached blocks. An older compiler without a cache uses its managed peak. Reuse counts refer to the candidate.

| Case | Reserved peak bytes | Blocks reused | Cached bytes at exit |
| --- | ---: | ---: | ---: |
| race | 0 → 0 | 0 | 0 |
| fib | 0 → 0 | 0 | 0 |
| primes | 0 → 0 | 0 | 0 |
| laps | 66,792 → 50,171 | 396,789 | 0 |
| utf8 | 66,170 → 50,141 | 669,520 | 0 |
| list | 218,544 → 203,136 | 0 | 0 |
| map | 116,976 → 111,296 | 0 | 0 |
| strings | 69,629 → 52,095 | 156,255 | 0 |
| gc | 166,624 → 125,440 | 489,890 | 0 |
| inspect | 218,544 → 173,216 | 0 | 0 |

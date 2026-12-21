# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T00:39:00+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 50.96 → 51.62 | +1.3% | 14464 → 14464 | +0.0% | 10.805 → 10.822 | 1.00× | 0.023 → 0.031 |
| fib | 46.52 → 47.70 | +2.5% | 14464 → 14464 | +0.0% | 6.671 → 6.672 | 1.00× | 0.008 → 0.009 |
| primes | 53.15 → 53.89 | +1.4% | 14464 → 14464 | +0.0% | 58.658 → 58.570 | 1.00× | 0.074 → 0.038 |
| laps | 153.48 → 154.02 | +0.4% | 18816 → 18816 | +0.0% | 10.283 → 10.518 | 0.98× | 0.075 → 0.078 |
| utf8 | 201.45 → 211.45 | +5.0% | 35584 → 35584 | +0.0% | 19.917 → 19.596 | 1.02× | 0.095 → 0.122 |
| list | 111.77 → 113.12 | +1.2% | 18568 → 18568 | +0.0% | 0.862 → 0.890 | 0.97× | 0.012 → 0.010 |
| map | 140.62 → 147.49 | +4.9% | 18568 → 18568 | +0.0% | 1.408 → 1.420 | 0.99× | 0.011 → 0.013 |
| strings | 163.80 → 171.39 | +4.6% | 19456 → 19456 | +0.0% | 13.886 → 11.563 | 1.20× | 0.063 → 0.074 |
| gc | 126.32 → 127.12 | +0.6% | 18568 → 18568 | +0.0% | 22.985 → 23.883 | 0.96× | 0.112 → 0.047 |
| inspect | 93.89 → 94.34 | +0.5% | 14472 → 14472 | +0.0% | 0.739 → 0.723 | 1.02× | 0.026 → 0.015 |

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

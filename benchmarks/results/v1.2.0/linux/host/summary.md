# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T03:11:51+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 61.11 → 61.94 | +1.4% | 14464 → 14464 | +0.0% | 13.225 → 13.200 | 1.00× | 0.055 → 0.059 |
| fib | 55.48 → 56.32 | +1.5% | 14464 → 14464 | +0.0% | 7.712 → 7.701 | 1.00× | 0.033 → 0.034 |
| primes | 63.88 → 64.67 | +1.2% | 14464 → 14464 | +0.0% | 66.810 → 66.873 | 1.00× | 0.095 → 0.047 |
| laps | 188.98 → 189.73 | +0.4% | 18816 → 18816 | +0.0% | 13.156 → 13.306 | 0.99× | 0.124 → 0.079 |
| utf8 | 250.15 → 263.52 | +5.3% | 35584 → 35584 | +0.0% | 22.631 → 23.419 | 0.97× | 0.162 → 0.130 |
| list | 140.18 → 140.48 | +0.2% | 18568 → 18568 | +0.0% | 0.992 → 1.032 | 0.96× | 0.011 → 0.013 |
| map | 175.24 → 183.67 | +4.8% | 18568 → 18568 | +0.0% | 2.069 → 2.126 | 0.97× | 0.011 → 0.017 |
| strings | 205.45 → 213.44 | +3.9% | 19456 → 19456 | +0.0% | 16.065 → 12.970 | 1.24× | 0.105 → 0.049 |
| gc | 158.31 → 158.88 | +0.4% | 18568 → 18568 | +0.0% | 25.991 → 26.996 | 0.96× | 0.127 → 0.285 |
| inspect | 115.55 → 117.77 | +1.9% | 14472 → 14472 | +0.0% | 0.876 → 0.858 | 1.02× | 0.010 → 0.014 |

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

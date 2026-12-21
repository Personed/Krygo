# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T02:24:21+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 61.17 → 62.07 | +1.5% | 14464 → 14464 | +0.0% | 13.248 → 13.258 | 1.00× | 0.050 → 0.029 |
| fib | 55.86 → 56.55 | +1.2% | 14464 → 14464 | +0.0% | 7.739 → 7.739 | 1.00× | 0.013 → 0.012 |
| primes | 64.63 → 65.10 | +0.7% | 14464 → 14464 | +0.0% | 67.233 → 67.160 | 1.00× | 0.247 → 0.170 |
| laps | 190.24 → 191.24 | +0.5% | 18816 → 18816 | +0.0% | 13.075 → 13.308 | 0.98× | 0.079 → 0.092 |
| utf8 | 250.42 → 263.98 | +5.4% | 35584 → 35584 | +0.0% | 22.684 → 23.530 | 0.96× | 0.126 → 0.076 |
| list | 137.97 → 139.25 | +0.9% | 18568 → 18568 | +0.0% | 0.999 → 1.036 | 0.96× | 0.012 → 0.010 |
| map | 174.57 → 183.29 | +5.0% | 18568 → 18568 | +0.0% | 2.073 → 2.102 | 0.99× | 0.011 → 0.020 |
| strings | 203.22 → 211.69 | +4.2% | 19456 → 19456 | +0.0% | 16.086 → 13.088 | 1.23× | 0.047 → 0.095 |
| gc | 156.05 → 157.77 | +1.1% | 18568 → 18568 | +0.0% | 25.602 → 26.524 | 0.97× | 0.271 → 0.239 |
| inspect | 113.26 → 114.13 | +0.8% | 14472 → 14472 | +0.0% | 0.896 → 0.877 | 1.02× | 0.010 → 0.013 |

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

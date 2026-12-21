# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-21T01:12:19+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 52.39 → 52.82 | +0.8% | 14464 → 14464 | +0.0% | 10.840 → 10.842 | 1.00× | 0.011 → 0.011 |
| fib | 48.01 → 48.93 | +1.9% | 14464 → 14464 | +0.0% | 6.691 → 6.672 | 1.00× | 0.023 → 0.020 |
| primes | 54.55 → 55.14 | +1.1% | 14464 → 14464 | +0.0% | 58.675 → 58.716 | 1.00× | 0.035 → 0.056 |
| laps | 155.02 → 157.03 | +1.3% | 18816 → 18816 | +0.0% | 10.368 → 10.604 | 0.98× | 0.074 → 0.037 |
| utf8 | 204.01 → 215.49 | +5.6% | 35584 → 35584 | +0.0% | 20.011 → 19.624 | 1.02× | 0.081 → 0.082 |
| list | 113.32 → 114.38 | +0.9% | 18568 → 18568 | +0.0% | 0.865 → 0.896 | 0.97× | 0.011 → 0.013 |
| map | 143.45 → 150.91 | +5.2% | 18568 → 18568 | +0.0% | 1.434 → 1.433 | 1.00× | 0.019 → 0.017 |
| strings | 167.57 → 173.73 | +3.7% | 19456 → 19456 | +0.0% | 14.053 → 11.655 | 1.21× | 0.100 → 0.081 |
| gc | 128.54 → 129.74 | +0.9% | 18568 → 18568 | +0.0% | 23.015 → 23.927 | 0.96× | 0.085 → 0.094 |
| inspect | 95.01 → 95.04 | +0.0% | 14472 → 14472 | +0.0% | 0.747 → 0.737 | 1.01× | 0.009 → 0.012 |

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

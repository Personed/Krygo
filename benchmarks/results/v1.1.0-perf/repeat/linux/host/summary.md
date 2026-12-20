# C11 backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

INTEL(R) XEON(R) PLATINUM 8573C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:56:43+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 57.11 → 57.16 | +0.1% | 14464 → 14464 | +0.0% | 15.764 → 15.748 | 1.00× | 0.099 → 0.069 |
| fib | 52.42 → 52.39 | -0.0% | 14464 → 14464 | +0.0% | 7.735 → 7.701 | 1.00× | 0.057 → 0.048 |
| primes | 60.14 → 60.65 | +0.8% | 14464 → 14464 | +0.0% | 73.082 → 73.129 | 1.00× | 0.141 → 0.155 |
| laps | 186.34 → 187.40 | +0.6% | 18816 → 18816 | +0.0% | 12.658 → 12.727 | 0.99× | 0.062 → 0.071 |
| utf8 | 249.20 → 249.03 | -0.1% | 35584 → 35584 | +0.0% | 22.609 → 22.680 | 1.00× | 0.157 → 0.078 |
| list | 133.06 → 133.19 | +0.1% | 18568 → 18568 | +0.0% | 0.869 → 0.873 | 1.00× | 0.018 → 0.021 |
| map | 172.16 → 171.56 | -0.3% | 18568 → 18568 | +0.0% | 2.007 → 2.002 | 1.00× | 0.020 → 0.013 |
| strings | 201.23 → 201.51 | +0.1% | 19456 → 19456 | +0.0% | 15.088 → 15.052 | 1.00× | 0.051 → 0.093 |
| gc | 152.11 → 152.02 | -0.1% | 18568 → 18568 | +0.0% | 26.196 → 26.292 | 1.00× | 0.124 → 0.115 |
| inspect | 110.83 → 110.66 | -0.2% | 14472 → 14472 | +0.0% | 0.777 → 0.781 | 0.99× | 0.008 → 0.016 |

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

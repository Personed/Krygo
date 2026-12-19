# C11 backend comparison

Baseline `42ff6c336aa3281dceb100081fc834e57d224cbc`

Candidate `2080dcdd0edc5120f0a7c18d4433ac676ba8d0aa`

AMD EPYC 9V74 80-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T19:51:21+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.0 (0ef1bc386 2026-11-09) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 12 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 51.79 → 50.80 | -1.9% | 14504 → 14504 | +0.0% | 11.129 → 11.132 | 1.00× | 0.115 → 0.138 |
| fib | 43.78 → 43.47 | -0.7% | 14504 → 14504 | +0.0% | 6.312 → 6.352 | 0.99× | 0.132 → 0.161 |
| primes | 52.34 → 52.70 | +0.7% | 14504 → 14504 | +0.0% | 62.030 → 62.389 | 0.99× | 1.336 → 1.782 |
| laps | 155.86 → 154.97 | -0.6% | 18944 → 18944 | +0.0% | 13.938 → 13.521 | 1.03× | 0.456 → 0.548 |
| utf8 | 202.37 → 201.87 | -0.3% | 31584 → 31584 | +0.0% | 24.222 → 23.655 | 1.02× | 0.547 → 0.643 |
| list | 110.92 → 108.85 | -1.9% | 14536 → 14536 | +0.0% | 1.043 → 1.012 | 1.03× | 0.071 → 0.056 |
| map | 139.62 → 138.66 | -0.7% | 18648 → 18648 | +0.0% | 1.997 → 1.431 | 1.40× | 0.066 → 0.045 |
| strings | 159.06 → 156.22 | -1.8% | 19552 → 19552 | +0.0% | 16.698 → 15.162 | 1.10× | 0.404 → 0.288 |
| gc | 127.92 → 122.82 | -4.0% | 18632 → 18632 | +0.0% | 26.683 → 27.961 | 0.95× | 0.828 → 0.744 |
| inspect | 97.25 → 95.17 | -2.1% | 14536 → 14536 | +0.0% | 7.887 → 0.849 | 9.30× | 0.191 → 0.028 |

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

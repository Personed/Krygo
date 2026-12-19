# C11 backend comparison

Baseline `2431e67637dbda441871bdc6407976b414a823af`

Candidate `a1c4b4ef64730d683c1d7240058ed34eb89d3d63`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T20:24:57+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 12 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 56.89 → 51.47 | -9.5% | 14504 → 14504 | +0.0% | 13.524 → 13.352 | 1.01× | 0.967 → 0.912 |
| fib | 43.72 → 46.33 | +6.0% | 14504 → 14504 | +0.0% | 6.258 → 6.274 | 1.00× | 0.818 → 0.664 |
| primes | 54.02 → 53.09 | -1.7% | 14504 → 14504 | +0.0% | 66.021 → 63.711 | 1.04× | 5.863 → 4.419 |
| laps | 153.40 → 163.01 | +6.3% | 18944 → 18944 | +0.0% | 11.935 → 12.599 | 0.95× | 1.216 → 1.498 |
| utf8 | 205.04 → 202.89 | -1.0% | 31584 → 31584 | +0.0% | 19.045 → 18.618 | 1.02× | 1.885 → 1.506 |
| list | 108.59 → 108.71 | +0.1% | 14536 → 14536 | +0.0% | 0.863 → 0.841 | 1.03× | 0.074 → 0.077 |
| map | 152.90 → 160.10 | +4.7% | 18648 → 18648 | +0.0% | 1.401 → 1.527 | 0.92× | 0.178 → 0.227 |
| strings | 164.68 → 167.32 | +1.6% | 19552 → 19552 | +0.0% | 11.865 → 12.043 | 0.99× | 0.590 → 0.738 |
| gc | 114.81 → 115.55 | +0.6% | 18632 → 18632 | +0.0% | 23.142 → 22.208 | 1.04× | 2.828 → 2.020 |
| inspect | 90.57 → 88.51 | -2.3% | 14536 → 14536 | +0.0% | 0.689 → 0.714 | 0.97× | 0.054 → 0.063 |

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

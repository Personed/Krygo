# C11 backend comparison

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `d699df078a04db04ab10f07ccf97f5611608ead5`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T21:00:23+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 10 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 46.29 → 46.64 | +0.7% | 14504 → 14504 | +0.0% | 11.647 → 11.384 | 1.02× | 0.524 → 0.305 |
| fib | 44.15 → 45.24 | +2.5% | 14504 → 14504 | +0.0% | 5.886 → 5.829 | 1.01× | 0.304 → 0.264 |
| primes | 52.76 → 52.50 | -0.5% | 14504 → 14504 | +0.0% | 59.468 → 57.708 | 1.03× | 2.070 → 1.422 |
| laps | 140.32 → 139.84 | -0.3% | 18944 → 18944 | +0.0% | 11.059 → 10.798 | 1.02× | 0.376 → 0.425 |
| utf8 | 200.80 → 195.81 | -2.5% | 31584 → 31584 | +0.0% | 18.028 → 18.171 | 0.99× | 0.752 → 0.760 |
| list | 102.96 → 103.05 | +0.1% | 14536 → 14536 | +0.0% | 0.892 → 0.812 | 1.10× | 0.082 → 0.056 |
| map | 121.18 → 127.06 | +4.8% | 18648 → 18648 | +0.0% | 1.175 → 1.193 | 0.98× | 0.060 → 0.050 |
| strings | 134.74 → 136.84 | +1.6% | 19552 → 19552 | +0.0% | 11.981 → 12.065 | 0.99× | 0.618 → 0.485 |
| gc | 114.46 → 111.66 | -2.4% | 18632 → 18632 | +0.0% | 17.887 → 17.947 | 1.00× | 0.259 → 0.344 |
| inspect | 88.10 → 85.37 | -3.1% | 14536 → 14536 | +0.0% | 0.734 → 0.760 | 0.97× | 0.091 → 0.102 |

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

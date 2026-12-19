# C11 backend comparison

Baseline `2431e67637dbda441871bdc6407976b414a823af`

Candidate `d699df078a04db04ab10f07ccf97f5611608ead5`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T21:01:17+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 51.50 → 49.66 | -3.6% | 14504 → 14504 | +0.0% | 11.131 → 11.340 | 0.98× | 0.331 → 0.656 |
| fib | 42.73 → 42.00 | -1.7% | 14504 → 14504 | +0.0% | 5.784 → 5.651 | 1.02× | 0.293 → 0.212 |
| primes | 49.48 → 49.94 | +0.9% | 14504 → 14504 | +0.0% | 55.410 → 55.186 | 1.00× | 1.468 → 1.352 |
| laps | 138.75 → 135.57 | -2.3% | 18944 → 18944 | +0.0% | 10.244 → 10.286 | 1.00× | 0.272 → 0.573 |
| utf8 | 204.05 → 191.98 | -5.9% | 31584 → 31584 | +0.0% | 16.219 → 16.068 | 1.01× | 0.256 → 0.138 |
| list | 119.23 → 113.85 | -4.5% | 14536 → 14536 | +0.0% | 0.845 → 0.859 | 0.98× | 0.045 → 0.066 |
| map | 130.74 → 132.29 | +1.2% | 18648 → 18648 | +0.0% | 1.352 → 1.291 | 1.05× | 0.200 → 0.109 |
| strings | 154.77 → 161.76 | +4.5% | 19552 → 19552 | +0.0% | 11.754 → 11.532 | 1.02× | 0.755 → 0.633 |
| gc | 111.84 → 109.16 | -2.4% | 18632 → 18632 | +0.0% | 19.248 → 18.716 | 1.03× | 0.808 → 0.694 |
| inspect | 82.39 → 85.85 | +4.2% | 14536 → 14536 | +0.0% | 0.740 → 0.747 | 0.99× | 0.119 → 0.126 |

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

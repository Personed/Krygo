# C11 backend comparison

Baseline `64e4c97bbc5ec1ebff525b8b4f72a31b3fc8dfb7`

Candidate `e55476a65c662c4a05293eb57f65ad40ae0cdab0`

AMD EPYC 9V74 80-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T19:20:23+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.0 (0ef1bc386 2026-11-09) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 12 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 66.20 → 54.07 | -18.3% | 14512 → 14504 | -0.1% | 11.517 → 11.766 | 0.98× | 0.550 → 0.453 |
| fib | 64.51 → 48.71 | -24.5% | 14512 → 14504 | -0.1% | 6.382 → 6.475 | 0.99× | 0.153 → 0.254 |
| primes | 65.76 → 52.85 | -19.6% | 14512 → 14504 | -0.1% | 61.954 → 61.835 | 1.00× | 1.353 → 1.613 |
| laps | 153.63 → 153.56 | -0.0% | 18944 → 18944 | +0.0% | 19.177 → 14.225 | 1.35× | 0.535 → 0.580 |
| utf8 | 191.96 → 200.56 | +4.5% | 31584 → 31584 | +0.0% | 38.737 → 24.570 | 1.58× | 1.060 → 0.927 |
| list | 120.06 → 115.38 | -3.9% | 14536 → 14536 | +0.0% | 0.994 → 1.017 | 0.98× | 0.057 → 0.070 |
| map | 158.92 → 141.89 | -10.7% | 18656 → 18648 | -0.0% | 2.246 → 2.113 | 1.06× | 0.141 → 0.138 |
| strings | 170.90 → 161.28 | -5.6% | 19552 → 19552 | +0.0% | 83.132 → 16.919 | 4.91× | 2.027 → 0.405 |
| gc | 116.18 → 117.78 | +1.4% | 18632 → 18632 | +0.0% | 31.026 → 27.044 | 1.15× | 0.881 → 0.486 |

## Separate allocation runs

Counts cover calls to malloc, calloc and realloc from generated code. Requested bytes are cumulative. Peak bytes refer to the managed heap. Both compilers finished with zero live managed bytes.

| Case | Calls | Requested bytes | Peak bytes | Collections |
| --- | ---: | ---: | ---: | ---: |
| race | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| fib | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| primes | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| laps | 400,001 → 3,703 | 25,066,715 → 226,251 | 66,180 → 66,180 | 381 → 381 |
| utf8 | 925,001 → 1,058 | 55,175,112 → 66,233 | 66,522 → 66,170 | 762 → 642 |
| list | 45 → 45 | 703,344 → 703,344 | 218,544 → 218,544 | 7 → 7 |
| map | 40 → 40 | 332,384 → 332,384 | 116,976 → 116,976 | 4 → 4 |
| strings | 240,005 → 3,704 | 61,614,280 → 1,248,115 | 67,531 → 67,611 | 925 → 811 |
| gc | 500,335 → 6,809 | 44,168,736 → 738,448 | 165,568 → 165,568 | 386 → 386 |

## Block reuse

The reserved peak includes cached blocks. An older compiler without a cache uses its managed peak. Reuse counts refer to the candidate.

| Case | Reserved peak bytes | Blocks reused | Cached bytes at exit |
| --- | ---: | ---: | ---: |
| race | 0 → 0 | 0 | 0 |
| fib | 0 → 0 | 0 | 0 |
| primes | 0 → 0 | 0 | 0 |
| laps | 66,180 → 66,792 | 396,298 | 0 |
| utf8 | 66,522 → 66,170 | 673,943 | 0 |
| list | 218,544 → 218,544 | 0 | 0 |
| map | 116,976 → 116,976 | 0 | 0 |
| strings | 67,531 → 69,629 | 156,300 | 0 |
| gc | 165,568 → 166,624 | 493,526 | 0 |

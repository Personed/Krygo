# C11 backend comparison

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `031c2bccb292ad5278d9e50816957a9569dfc6cd`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T21:35:18+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 10 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 47.69 → 47.56 | -0.3% | 14504 → 14504 | +0.0% | 11.560 → 11.434 | 1.01× | 0.406 → 0.443 |
| fib | 42.58 → 43.10 | +1.2% | 14504 → 14504 | +0.0% | 5.664 → 5.707 | 0.99× | 0.136 → 0.129 |
| primes | 49.45 → 51.75 | +4.7% | 14504 → 14504 | +0.0% | 56.149 → 55.987 | 1.00× | 2.213 → 2.634 |
| laps | 140.25 → 136.64 | -2.6% | 18944 → 18944 | +0.0% | 9.995 → 9.939 | 1.01× | 0.163 → 0.133 |
| utf8 | 199.07 → 191.00 | -4.1% | 31584 → 31584 | +0.0% | 17.597 → 17.729 | 0.99× | 1.087 → 1.509 |
| list | 102.59 → 104.71 | +2.1% | 14536 → 14536 | +0.0% | 0.818 → 0.820 | 1.00× | 0.044 → 0.039 |
| map | 136.24 → 131.11 | -3.8% | 18648 → 18648 | +0.0% | 1.323 → 1.286 | 1.03× | 0.072 → 0.066 |
| strings | 157.95 → 154.30 | -2.3% | 19552 → 19552 | +0.0% | 11.266 → 11.246 | 1.00× | 0.385 → 0.493 |
| gc | 109.34 → 112.93 | +3.3% | 18632 → 18632 | +0.0% | 19.346 → 19.110 | 1.01× | 0.813 → 0.738 |
| inspect | 94.55 → 95.06 | +0.5% | 14536 → 14536 | +0.0% | 0.807 → 0.827 | 0.98× | 0.080 → 0.081 |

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

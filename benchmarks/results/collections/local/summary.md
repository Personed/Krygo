# C11 backend comparison

Baseline `bd28bfa476915bff923434937cc74f62efef6589`

Candidate `e502c20108e11fda2ddbd2bf82227aa23abd2d7e`

AMD EPYC 9V74 80-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T18:55:34+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.0 (0ef1bc386 2026-11-09) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 12 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 65.66 → 65.73 | +0.1% | 14512 → 14512 | +0.0% | 11.034 → 10.925 | 1.01× | 0.181 → 0.161 |
| fib | 60.64 → 61.77 | +1.9% | 14512 → 14512 | +0.0% | 6.194 → 6.219 | 1.00× | 0.052 → 0.053 |
| primes | 68.51 → 68.86 | +0.5% | 14512 → 14512 | +0.0% | 60.383 → 61.189 | 0.99× | 1.024 → 1.884 |
| laps | 148.09 → 144.81 | -2.2% | 18944 → 18944 | +0.0% | 18.655 → 18.631 | 1.00× | 0.453 → 0.478 |
| utf8 | 190.23 → 193.33 | +1.6% | 31584 → 31584 | +0.0% | 38.169 → 38.253 | 1.00× | 0.943 → 0.736 |
| list | 115.92 → 114.69 | -1.1% | 18640 → 14536 | -22.0% | 16.896 → 0.990 | 17.06× | 0.735 → 0.041 |
| map | 149.87 → 158.50 | +5.8% | 18648 → 18656 | +0.0% | 19.420 → 2.124 | 9.14× | 0.201 → 0.047 |

## Separate allocation runs

Counts cover calls to malloc, calloc and realloc from generated code. Requested bytes are cumulative. Peak bytes refer to the managed heap. Both compilers finished with zero live managed bytes.

| Case | Calls | Requested bytes | Peak bytes | Collections |
| --- | ---: | ---: | ---: | ---: |
| race | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| fib | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| primes | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 1 |
| laps | 400,001 → 400,001 | 25,066,715 → 25,066,715 | 66,180 → 66,180 | 381 → 381 |
| utf8 | 925,001 → 925,001 | 55,175,112 → 55,175,112 | 66,522 → 66,522 | 762 → 762 |
| list | 12,289 → 45 | 403,341,360 → 703,344 | 328,112 → 218,544 | 2,392 → 7 |
| map | 16,642 → 40 | 528,261,216 → 332,384 | 229,040 → 116,976 | 5,344 → 4 |

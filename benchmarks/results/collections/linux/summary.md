# C11 backend comparison

Baseline `4ce61402621b2ede693afd14e3d234fe58dee455`

Candidate `0e0ede322733f19c3a9431a93b928c5a22b7782f`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T18:58:12+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 67.08 → 66.90 | -0.3% | 14464 → 14464 | +0.0% | 10.822 → 10.827 | 1.00× | 0.010 → 0.011 |
| fib | 62.46 → 62.85 | +0.6% | 14464 → 14464 | +0.0% | 6.673 → 6.670 | 1.00× | 0.011 → 0.014 |
| primes | 69.04 → 69.27 | +0.3% | 14464 → 14464 | +0.0% | 58.469 → 58.476 | 1.00× | 0.039 → 0.050 |
| laps | 150.83 → 151.14 | +0.2% | 18816 → 18816 | +0.0% | 18.684 → 18.709 | 1.00× | 0.071 → 0.062 |
| utf8 | 207.88 → 208.29 | +0.2% | 35584 → 35584 | +0.0% | 40.258 → 40.224 | 1.00× | 0.221 → 0.123 |
| list | 130.47 → 125.94 | -3.5% | 18568 → 18568 | +0.0% | 15.987 → 0.903 | 17.69× | 0.026 → 0.012 |
| map | 165.26 → 176.03 | +6.5% | 18568 → 18568 | +0.0% | 18.878 → 2.098 | 9.00× | 0.036 → 0.007 |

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

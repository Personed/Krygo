# C11 backend comparison

Baseline `06abc23bee7246250a62ecd55526cf986c429828`

Candidate `98cbcf0b381c1b987707ce3cfffd5feca663cec8`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T16:13:04+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 102.26 → 71.59 | -30.0% | 17040 → 14464 | -15.1% | 14.395 → 11.506 | 1.25× | 0.141 → 0.088 |
| fib | 114.16 → 67.50 | -40.9% | 17200 → 14464 | -15.9% | 7.169 → 7.166 | 1.00× | 0.046 → 0.121 |
| primes | 102.96 → 72.15 | -29.9% | 17040 → 14464 | -15.1% | 70.541 → 61.068 | 1.16× | 0.963 → 1.295 |
| laps | 234.26 → 164.85 | -29.6% | 26336 → 18816 | -28.6% | 24.885 → 20.928 | 1.19× | 0.384 → 0.306 |
| utf8 | 348.96 → 231.51 | -33.7% | 161960 → 35584 | -78.0% | 48.427 → 43.561 | 1.11× | 0.662 → 0.412 |

## Separate allocation runs

Counts cover calls to malloc, calloc and realloc from generated code. Requested bytes are cumulative. Peak bytes refer to the managed heap. Both compilers finished with zero live managed bytes.

| Case | Calls | Requested bytes | Peak bytes | Collections |
| --- | ---: | ---: | ---: | ---: |
| race | 1 → 0 | 56 → 0 | 56 → 0 | 1 → 1 |
| fib | 1 → 0 | 56 → 0 | 56 → 0 | 1 → 1 |
| primes | 1 → 0 | 54 → 0 | 54 → 0 | 1 → 1 |
| laps | 400,002 → 400,001 | 25,066,773 → 25,066,715 | 66,180 → 66,180 | 381 → 381 |
| utf8 | 1,025,002 → 925,001 | 59,050,168 → 55,175,112 | 66,522 → 66,522 | 762 → 762 |

# C11 backend comparison

Baseline `06abc23bee7246250a62ecd55526cf986c429828`

Candidate `c1fabe6afd4a7801a0efed3fc581ff6cbf8bd4af`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T16:10:13+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 60 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 12 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 83.19 → 56.30 | -32.3% | 17104 → 14512 | -15.2% | 13.712 → 10.238 | 1.34× | 0.247 → 0.264 |
| fib | 89.61 → 49.89 | -44.3% | 17272 → 14512 | -16.0% | 5.998 → 5.582 | 1.07× | 0.195 → 0.188 |
| primes | 82.92 → 55.83 | -32.7% | 17136 → 14512 | -15.3% | 63.128 → 54.302 | 1.16× | 0.985 → 0.794 |
| laps | 181.58 → 125.61 | -30.8% | 22376 → 18944 | -15.3% | 17.619 → 14.470 | 1.22× | 0.427 → 0.432 |
| utf8 | 282.01 → 166.08 | -41.1% | 162048 → 31584 | -80.5% | 31.261 → 27.490 | 1.14× | 0.826 → 0.602 |

## Separate allocation runs

Counts cover calls to malloc, calloc and realloc from generated code. Requested bytes are cumulative. Peak bytes refer to the managed heap. Both compilers finished with zero live managed bytes.

| Case | Calls | Requested bytes | Peak bytes | Collections |
| --- | ---: | ---: | ---: | ---: |
| race | 1 → 0 | 56 → 0 | 56 → 0 | 1 → 1 |
| fib | 1 → 0 | 56 → 0 | 56 → 0 | 1 → 1 |
| primes | 1 → 0 | 54 → 0 | 54 → 0 | 1 → 1 |
| laps | 400,002 → 400,001 | 25,066,773 → 25,066,715 | 66,180 → 66,180 | 381 → 381 |
| utf8 | 1,025,002 → 925,001 | 59,050,168 → 55,175,112 | 66,522 → 66,522 | 762 → 762 |

# C11 backend comparison

Baseline `cc9f53b4040e6b3ead95dc25641a312ad406ddf9`

Candidate `870386eac3165e2bb7ff56eed9ad1817dfd26d8f`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-19T15:28:24+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 12 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of four fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times.

| Case | Before ms | After ms | Speedup | MAD ms | Build ms | Binary bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 16.339 | 15.417 | 1.06× | 0.036 → 0.039 | 87.50 → 81.58 | 17040 → 17040 |
| fib | 34.699 | 5.651 | 6.14× | 0.149 → 0.018 | 95.31 → 92.21 | 17152 → 17200 |
| primes | 92.822 | 90.939 | 1.02× | 0.165 → 0.072 | 99.47 → 82.76 | 17120 → 17040 |
| laps | 43.892 | 19.470 | 2.25× | 0.122 → 0.084 | 174.21 → 196.14 | 21912 → 26336 |
| utf8 | 103.051 | 38.861 | 2.65× | 0.173 → 0.236 | 250.29 → 295.20 | 161144 → 161960 |

## Separate allocation runs

Counts cover calls to malloc, calloc and realloc from generated code. Requested bytes are cumulative. Peak bytes refer to the managed heap. Both compilers finished with zero live managed bytes.

| Case | Calls | Requested bytes | Peak bytes | Collections |
| --- | ---: | ---: | ---: | ---: |
| race | 1 → 1 | 56 → 56 | 56 → 56 | 1 → 1 |
| fib | 1 → 1 | 56 → 56 | 56 → 56 | 1 → 1 |
| primes | 1 → 1 | 54 → 54 | 54 → 54 | 1 → 1 |
| laps | 1,300,004 → 400,002 | 81,066,870 → 25,066,773 | 66,236 → 66,180 | 986 → 381 |
| utf8 | 2,925,006 → 1,025,002 | 179,800,432 → 59,050,168 | 67,265 → 66,522 | 2,106 → 762 |

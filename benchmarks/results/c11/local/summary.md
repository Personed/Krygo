# C11 backend comparison

Baseline `cc9f53b4040e6b3ead95dc25641a312ad406ddf9`

Candidate `c5d65c8307ccf4c243693cb9fb8ece4d34494895`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 1 available CPU(s) · 2026-12-19T15:25:21+00:00

cc (Debian 14.2.0-19) 14.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 16 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of four fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times.

| Case | Before ms | After ms | Speedup | MAD ms | Build ms | Binary bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 28.966 | 13.372 | 2.17× | 0.628 → 0.183 | 75.61 → 72.30 | 17120 → 17104 |
| fib | 37.576 | 5.797 | 6.48× | 0.667 → 0.137 | 93.55 → 86.58 | 17224 → 17272 |
| primes | 633.889 | 60.967 | 10.40× | 15.418 → 1.507 | 92.20 → 78.91 | 17232 → 17136 |
| laps | 31.162 | 16.524 | 1.89× | 0.582 → 0.135 | 152.14 → 167.85 | 22032 → 22376 |
| utf8 | 61.895 | 31.186 | 1.98× | 1.696 → 1.594 | 209.37 → 247.99 | 161208 → 162048 |

## Separate allocation runs

Counts cover calls to malloc, calloc and realloc from generated code. Requested bytes are cumulative. Peak bytes refer to the managed heap. Both compilers finished with zero live managed bytes.

| Case | Calls | Requested bytes | Peak bytes | Collections |
| --- | ---: | ---: | ---: | ---: |
| race | 1 → 1 | 56 → 56 | 56 → 56 | 1 → 1 |
| fib | 1 → 1 | 56 → 56 | 56 → 56 | 1 → 1 |
| primes | 1 → 1 | 54 → 54 | 54 → 54 | 1 → 1 |
| laps | 1,300,004 → 400,002 | 81,066,870 → 25,066,773 | 66,236 → 66,180 | 986 → 381 |
| utf8 | 2,925,006 → 1,025,002 | 179,800,432 → 59,050,168 | 67,265 → 66,522 | 2,106 → 762 |

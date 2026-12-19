# C11 backend comparison

Baseline `2431e67637dbda441871bdc6407976b414a823af`

Candidate `72f3e04bcc88b18b88f43674223510601f3945ef`

INTEL(R) XEON(R) PLATINUM 8573C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T20:28:21+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 57.53 → 57.49 | -0.1% | 14464 → 14464 | +0.0% | 15.711 → 15.716 | 1.00× | 0.067 → 0.078 |
| fib | 52.53 → 52.50 | -0.0% | 14464 → 14464 | +0.0% | 7.712 → 7.710 | 1.00× | 0.036 → 0.049 |
| primes | 60.39 → 60.34 | -0.1% | 14464 → 14464 | +0.0% | 73.265 → 73.252 | 1.00× | 0.053 → 0.101 |
| laps | 179.79 → 179.09 | -0.4% | 18816 → 18816 | +0.0% | 14.005 → 13.970 | 1.00× | 0.042 → 0.074 |
| utf8 | 246.25 → 245.52 | -0.3% | 35584 → 35584 | +0.0% | 24.429 → 24.428 | 1.00× | 0.103 → 0.158 |
| list | 133.96 → 134.18 | +0.2% | 18568 → 18568 | +0.0% | 0.873 → 0.874 | 1.00× | 0.038 → 0.015 |
| map | 171.84 → 171.15 | -0.4% | 18568 → 18568 | +0.0% | 2.011 → 2.012 | 1.00× | 0.017 → 0.023 |
| strings | 202.06 → 201.31 | -0.4% | 19456 → 19456 | +0.0% | 15.051 → 15.040 | 1.00× | 0.053 → 0.061 |
| gc | 152.79 → 152.57 | -0.1% | 18568 → 18568 | +0.0% | 26.292 → 26.192 | 1.00× | 0.101 → 0.088 |
| inspect | 111.19 → 111.33 | +0.1% | 14472 → 14472 | +0.0% | 0.722 → 0.727 | 0.99× | 0.015 → 0.018 |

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

# Native executable comparison

Baseline `2431e67637dbda441871bdc6407976b414a823af`

Candidate `72f3e04bcc88b18b88f43674223510601f3945ef`

INTEL(R) XEON(R) PLATINUM 8573C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-19T20:28:21+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 1.11 → 1.10 | -0.5% | 930 → 726 | -21.9% | 26.732 → 17.152 | 1.56× | 0.057 → 0.023 |
| fib | 0.99 → 0.97 | -1.4% | 653 → 553 | -15.3% | 12.417 → 7.508 | 1.65× | 0.039 → 0.026 |
| primes | 1.03 → 1.02 | -0.9% | 970 → 657 | -32.3% | 118.950 → 117.728 | 1.01× | 0.074 → 0.073 |
| calls | 1.01 → 0.97 | -3.3% | 772 → 625 | -19.0% | 10.953 → 6.493 | 1.69× | 0.040 → 0.035 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T18:15:25+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 235.67 → 237.10 | +0.6% | 363632 → 363584 | -0.0% | 8.867 → 3.676 | 2.41× | 0.046 → 0.017 |
| fib | 234.78 → 236.63 | +0.8% | 364672 → 365904 | +0.3% | 1.960 → 1.603 | 1.22× | 0.021 → 0.030 |
| primes | 235.43 → 233.51 | -0.8% | 363816 → 363816 | +0.0% | 33.052 → 33.042 | 1.00× | 0.092 → 0.048 |
| laps | 257.95 → 259.89 | +0.8% | 368216 → 368216 | +0.0% | 6.695 → 6.705 | 1.00× | 0.098 → 0.090 |
| utf8 | 235.57 → 233.64 | -0.8% | 381992 → 381992 | +0.0% | 7.946 → 7.759 | 1.02× | 0.052 → 0.024 |
| list | 234.67 → 235.71 | +0.4% | 364224 → 363672 | -0.2% | 0.679 → 0.665 | 1.02× | 0.010 → 0.013 |
| map | 272.55 → 270.92 | -0.6% | 380832 → 380832 | +0.0% | 0.816 → 0.810 | 1.01× | 0.015 → 0.007 |
| strings | 252.83 → 253.99 | +0.5% | 369952 → 369952 | +0.0% | 4.433 → 4.435 | 1.00× | 0.013 → 0.026 |
| gc | 253.40 → 247.72 | -2.2% | 365304 → 365304 | +0.0% | 3.144 → 3.138 | 1.00× | 0.066 → 0.060 |
| inspect | 232.65 → 238.96 | +2.7% | 363552 → 363528 | -0.0% | 0.659 → 0.662 | 1.00× | 0.006 → 0.015 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

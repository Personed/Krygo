# Native executable comparison

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T22:11:27+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target native`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 4.83 → 4.33 | -10.4% | 2560 → 2560 | +0.0% | 11.253 → 11.156 | 1.01× | 0.138 → 0.123 |
| fib | 4.96 → 4.35 | -12.2% | 2048 → 2048 | +0.0% | 8.705 → 8.660 | 1.01× | 0.065 → 0.099 |
| primes | 4.99 → 4.54 | -9.0% | 2560 → 2560 | +0.0% | 63.745 → 55.874 | 1.14× | 0.496 → 0.529 |
| calls | 5.46 → 4.84 | -11.3% | 2560 → 2560 | +0.0% | 7.477 → 7.421 | 1.01× | 0.144 → 0.079 |

Native uses the local executable backend selected by each compiler. Timing includes process creation. RSS samples are collected on Linux x86-64.

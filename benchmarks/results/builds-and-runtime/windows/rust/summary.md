# Default Rust backend comparison

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-19T22:11:27+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 738.90 → 625.68 | -15.3% | 188928 → 185856 | -1.6% | 18.530 → 18.581 | 1.00× | 0.607 → 0.613 |
| fib | 738.45 → 599.85 | -18.8% | 188928 → 185856 | -1.6% | 9.811 → 9.616 | 1.02× | 0.288 → 0.256 |
| primes | 702.24 → 586.83 | -16.4% | 188928 → 185856 | -1.6% | 55.110 → 55.004 | 1.00× | 1.203 → 1.430 |
| laps | 815.49 → 678.51 | -16.8% | 203264 → 198144 | -2.5% | 35.597 → 32.352 | 1.10× | 1.046 → 0.906 |
| utf8 | 786.84 → 678.95 | -13.7% | 216064 → 212992 | -1.4% | 93.771 → 86.397 | 1.09× | 0.946 → 1.035 |
| list | 713.66 → 595.90 | -16.5% | 190976 → 186880 | -2.1% | 77.353 → 5.223 | 14.81× | 1.035 → 0.190 |
| map | 801.84 → 700.71 | -12.6% | 206848 → 203264 | -1.7% | 5.537 → 5.529 | 1.00× | 0.087 → 0.091 |
| strings | 817.74 → 703.92 | -13.9% | 201728 → 198656 | -1.5% | 37.263 → 30.664 | 1.22× | 0.674 → 0.395 |
| gc | 795.28 → 660.59 | -16.9% | 193536 → 189440 | -2.1% | 2002.736 → 43.939 | 45.58× | 30.411 → 1.262 |
| inspect | 720.21 → 622.60 | -13.6% | 189440 → 186368 | -1.6% | 6.140 → 6.116 | 1.00× | 0.122 → 0.156 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

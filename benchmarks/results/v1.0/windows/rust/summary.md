# Default Rust backend comparison

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T08:12:24+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 957.98 → 824.65 | -13.9% | 185856 → 170496 | -8.3% | 22.786 → 20.020 | 1.14× | 0.188 → 0.138 |
| fib | 928.55 → 826.67 | -11.0% | 185856 → 171008 | -8.0% | 15.064 → 10.695 | 1.41× | 0.178 → 0.104 |
| primes | 949.18 → 827.52 | -12.8% | 185856 → 170496 | -8.3% | 74.827 → 74.763 | 1.00× | 0.216 → 0.310 |
| laps | 1084.98 → 917.99 | -15.4% | 198144 → 179712 | -9.3% | 54.871 → 53.483 | 1.03× | 0.510 → 0.405 |
| utf8 | 1177.59 → 1006.15 | -14.6% | 212992 → 190976 | -10.3% | 135.891 → 91.507 | 1.49× | 5.968 → 2.251 |
| list | 1319.28 → 1265.53 | -4.1% | 186880 → 171008 | -8.5% | 11.220 → 11.319 | 0.99× | 0.782 → 0.599 |
| map | 1490.99 → 1270.28 | -14.8% | 203264 → 185344 | -8.8% | 11.259 → 10.354 | 1.09× | 0.472 → 0.464 |
| strings | 1343.85 → 1057.80 | -21.3% | 198656 → 175616 | -11.6% | 52.185 → 35.610 | 1.47× | 0.389 → 0.507 |
| gc | 1022.76 → 880.66 | -13.9% | 189440 → 172544 | -8.9% | 70.115 → 50.393 | 1.39× | 0.779 → 0.361 |
| inspect | 962.34 → 815.76 | -15.2% | 185856 → 171008 | -8.0% | 8.010 → 7.920 | 1.01× | 0.057 → 0.070 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

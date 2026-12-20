# Default Rust backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T17:37:47+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 638.73 → 567.95 | -11.1% | 170496 → 171520 | +0.6% | 20.653 → 19.567 | 1.06× | 0.279 → 0.192 |
| fib | 652.68 → 594.42 | -8.9% | 171008 → 172544 | +0.9% | 8.414 → 8.422 | 1.00× | 0.147 → 0.087 |
| primes | 739.46 → 669.77 | -9.4% | 170496 → 171520 | +0.6% | 76.581 → 54.607 | 1.40× | 2.376 → 3.643 |
| laps | 820.68 → 686.06 | -16.4% | 179200 → 178176 | -0.6% | 31.897 → 19.974 | 1.60× | 0.710 → 0.392 |
| utf8 | 731.26 → 620.08 | -15.2% | 190464 → 188928 | -0.8% | 75.713 → 62.767 | 1.21× | 3.351 → 1.697 |
| list | 938.12 → 838.73 | -10.6% | 171008 → 172032 | +0.6% | 7.922 → 7.916 | 1.00× | 0.490 → 0.485 |
| map | 970.88 → 806.23 | -17.0% | 183808 → 186368 | +1.4% | 8.237 → 8.332 | 0.99× | 0.548 → 0.813 |
| strings | 881.00 → 831.01 | -5.7% | 175104 → 177152 | +1.2% | 22.202 → 17.718 | 1.25× | 1.441 → 1.212 |
| gc | 680.45 → 608.00 | -10.6% | 172032 → 173056 | +0.6% | 24.983 → 17.353 | 1.44× | 0.368 → 0.256 |
| inspect | 643.39 → 560.27 | -12.9% | 170496 → 171520 | +0.6% | 7.646 → 7.522 | 1.02× | 0.343 → 0.288 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

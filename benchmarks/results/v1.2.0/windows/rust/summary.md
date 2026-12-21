# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T02:25:10+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 429.03 → 436.55 | +1.8% | 169984 → 169984 | +0.0% | 8.322 → 8.253 | 1.01× | 0.082 → 0.080 |
| fib | 454.35 → 451.63 | -0.6% | 173056 → 173056 | +0.0% | 5.755 → 5.781 | 1.00× | 0.038 → 0.043 |
| primes | 431.47 → 439.03 | +1.8% | 169984 → 170496 | +0.3% | 39.876 → 40.022 | 1.00× | 0.175 → 0.267 |
| laps | 479.67 → 483.36 | +0.8% | 178176 → 178688 | +0.3% | 9.258 → 9.208 | 1.01× | 0.128 → 0.098 |
| utf8 | 434.49 → 438.47 | +0.9% | 187904 → 187904 | +0.0% | 44.017 → 44.301 | 0.99× | 0.243 → 0.255 |
| list | 431.10 → 439.34 | +1.9% | 169984 → 170496 | +0.3% | 5.021 → 4.980 | 1.01× | 0.035 → 0.038 |
| map | 492.86 → 501.35 | +1.7% | 185344 → 185856 | +0.3% | 5.361 → 5.344 | 1.00× | 0.080 → 0.075 |
| strings | 465.42 → 472.38 | +1.5% | 176640 → 176640 | +0.0% | 11.576 → 11.759 | 0.98× | 0.097 → 0.099 |
| gc | 436.86 → 444.09 | +1.7% | 171520 → 171520 | +0.0% | 12.623 → 12.651 | 1.00× | 0.139 → 0.097 |
| inspect | 434.62 → 437.54 | +0.7% | 169984 → 169984 | +0.0% | 5.059 → 5.090 | 0.99× | 0.077 → 0.081 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

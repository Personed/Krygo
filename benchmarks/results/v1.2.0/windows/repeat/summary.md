# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T01:11:32+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 588.83 → 562.47 | -4.5% | 169984 → 171520 | +0.9% | 11.431 → 11.507 | 0.99× | 0.162 → 0.130 |
| primes | 567.28 → 570.95 | +0.6% | 169984 → 171520 | +0.9% | 46.771 → 46.848 | 1.00× | 0.106 → 0.097 |
| gc | 564.53 → 593.17 | +5.1% | 171520 → 173056 | +0.9% | 17.202 → 17.422 | 0.99× | 0.164 → 0.243 |
| list | 575.35 → 560.07 | -2.7% | 169984 → 171520 | +0.9% | 6.864 → 6.826 | 1.01× | 0.145 → 0.176 |
| inspect | 602.15 → 570.36 | -5.3% | 169984 → 171520 | +0.9% | 6.356 → 6.381 | 1.00× | 0.081 → 0.101 |
| fib | 562.84 → 575.52 | +2.3% | 173056 → 174592 | +0.9% | 7.932 → 7.919 | 1.00× | 0.321 → 0.249 |
| map | 627.83 → 674.81 | +7.5% | 185344 → 186880 | +0.8% | 7.081 → 7.077 | 1.00× | 0.448 → 0.516 |
| strings | 576.21 → 591.72 | +2.7% | 176640 → 177664 | +0.6% | 15.514 → 15.361 | 1.01× | 0.328 → 0.255 |
| utf8 | 556.32 → 592.34 | +6.5% | 187904 → 188416 | +0.3% | 30.954 → 30.986 | 1.00× | 0.308 → 0.312 |
| laps | 590.70 → 596.65 | +1.0% | 178176 → 179200 | +0.6% | 11.880 → 11.827 | 1.00× | 0.239 → 0.194 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

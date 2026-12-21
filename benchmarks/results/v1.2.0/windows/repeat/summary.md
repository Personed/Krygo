# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T00:37:43+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 441.56 → 455.70 | +3.2% | 169984 → 171520 | +0.9% | 9.535 → 9.618 | 0.99× | 0.304 → 0.291 |
| primes | 442.69 → 458.24 | +3.5% | 169984 → 171520 | +0.9% | 39.510 → 39.560 | 1.00× | 0.389 → 0.195 |
| gc | 456.45 → 467.97 | +2.5% | 171520 → 173056 | +0.9% | 13.001 → 12.967 | 1.00× | 0.186 → 0.251 |
| list | 449.63 → 468.01 | +4.1% | 169984 → 171520 | +0.9% | 5.456 → 5.475 | 1.00× | 0.148 → 0.129 |
| inspect | 445.48 → 447.34 | +0.4% | 169984 → 171520 | +0.9% | 5.225 → 5.227 | 1.00× | 0.044 → 0.062 |
| fib | 501.23 → 511.83 | +2.1% | 173056 → 174592 | +0.9% | 6.783 → 6.747 | 1.01× | 0.222 → 0.215 |
| map | 539.71 → 556.50 | +3.1% | 185344 → 186880 | +0.8% | 5.839 → 5.767 | 1.01× | 0.255 → 0.208 |
| strings | 534.54 → 551.45 | +3.2% | 176640 → 177664 | +0.6% | 13.987 → 14.141 | 0.99× | 0.317 → 0.246 |
| utf8 | 502.53 → 511.31 | +1.7% | 187904 → 188416 | +0.3% | 30.249 → 30.315 | 1.00× | 0.377 → 0.285 |
| laps | 541.60 → 556.94 | +2.8% | 178176 → 179200 | +0.6% | 11.457 → 11.403 | 1.00× | 0.225 → 0.284 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

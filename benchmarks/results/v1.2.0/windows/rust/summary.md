# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T02:09:12+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 563.58 → 572.63 | +1.6% | 169984 → 169984 | +0.0% | 11.005 → 11.008 | 1.00× | 0.144 → 0.172 |
| fib | 592.76 → 592.35 | -0.1% | 173056 → 173056 | +0.0% | 7.738 → 7.794 | 0.99× | 0.144 → 0.114 |
| primes | 571.21 → 593.08 | +3.8% | 169984 → 170496 | +0.3% | 51.492 → 51.402 | 1.00× | 0.298 → 0.534 |
| laps | 631.88 → 643.84 | +1.9% | 178176 → 178688 | +0.3% | 13.039 → 12.996 | 1.00× | 0.125 → 0.138 |
| utf8 | 593.78 → 597.48 | +0.6% | 187904 → 187904 | +0.0% | 48.138 → 48.576 | 0.99× | 0.769 → 0.543 |
| list | 566.28 → 572.01 | +1.0% | 169984 → 170496 | +0.3% | 6.346 → 6.280 | 1.01× | 0.124 → 0.092 |
| map | 658.15 → 668.20 | +1.5% | 185344 → 185856 | +0.3% | 6.881 → 6.836 | 1.01× | 0.086 → 0.062 |
| strings | 613.55 → 610.16 | -0.6% | 176640 → 176640 | +0.0% | 16.381 → 16.423 | 1.00× | 0.379 → 0.278 |
| gc | 579.49 → 579.12 | -0.1% | 171520 → 171520 | +0.0% | 17.527 → 17.766 | 0.99× | 0.277 → 0.296 |
| inspect | 568.76 → 577.02 | +1.5% | 169984 → 169984 | +0.0% | 6.639 → 6.653 | 1.00× | 0.084 → 0.053 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

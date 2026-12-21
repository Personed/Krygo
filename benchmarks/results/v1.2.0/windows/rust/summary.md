# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T00:39:43+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 506.61 → 520.16 | +2.7% | 169984 → 171520 | +0.9% | 10.601 → 10.668 | 0.99× | 0.151 → 0.119 |
| fib | 532.30 → 547.86 | +2.9% | 173056 → 174592 | +0.9% | 7.352 → 7.236 | 1.02× | 0.190 → 0.170 |
| primes | 509.38 → 516.26 | +1.4% | 169984 → 171520 | +0.9% | 45.710 → 45.716 | 1.00× | 0.089 → 0.087 |
| laps | 563.69 → 572.16 | +1.5% | 178176 → 179200 | +0.6% | 11.546 → 11.597 | 1.00× | 0.068 → 0.065 |
| utf8 | 512.62 → 528.01 | +3.0% | 187904 → 188416 | +0.3% | 42.715 → 43.106 | 0.99× | 0.265 → 0.305 |
| list | 504.55 → 512.46 | +1.6% | 169984 → 171520 | +0.9% | 5.931 → 5.947 | 1.00× | 0.045 → 0.070 |
| map | 571.77 → 599.44 | +4.8% | 185344 → 186880 | +0.8% | 6.307 → 6.298 | 1.00× | 0.101 → 0.092 |
| strings | 555.72 → 563.62 | +1.4% | 176640 → 177664 | +0.6% | 14.933 → 14.839 | 1.01× | 0.089 → 0.101 |
| gc | 525.54 → 540.67 | +2.9% | 171520 → 173056 | +0.9% | 16.271 → 16.547 | 0.98× | 0.243 → 0.252 |
| inspect | 515.82 → 529.12 | +2.6% | 169984 → 171520 | +0.9% | 6.085 → 6.081 | 1.00× | 0.065 → 0.058 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

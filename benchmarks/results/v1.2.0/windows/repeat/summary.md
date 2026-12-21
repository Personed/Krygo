# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T03:10:09+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 498.80 → 488.93 | -2.0% | 169984 → 169984 | +0.0% | 8.642 → 8.571 | 1.01× | 0.254 → 0.305 |
| primes | 456.09 → 464.97 | +1.9% | 169984 → 170496 | +0.3% | 41.637 → 41.536 | 1.00× | 0.385 → 0.324 |
| gc | 469.94 → 479.31 | +2.0% | 171520 → 171520 | +0.0% | 14.367 → 14.341 | 1.00× | 0.288 → 0.323 |
| list | 445.08 → 444.77 | -0.1% | 169984 → 170496 | +0.3% | 5.203 → 5.192 | 1.00× | 0.077 → 0.072 |
| inspect | 450.33 → 450.76 | +0.1% | 169984 → 169984 | +0.0% | 5.220 → 5.215 | 1.00× | 0.099 → 0.081 |
| fib | 469.33 → 466.58 | -0.6% | 173056 → 173056 | +0.0% | 6.187 → 6.146 | 1.01× | 0.131 → 0.153 |
| map | 512.78 → 509.95 | -0.6% | 185344 → 185856 | +0.3% | 5.383 → 5.361 | 1.00× | 0.095 → 0.097 |
| strings | 498.97 → 493.70 | -1.1% | 176640 → 176640 | +0.0% | 12.178 → 12.313 | 0.99× | 0.211 → 0.220 |
| utf8 | 468.44 → 467.98 | -0.1% | 187904 → 187904 | +0.0% | 28.563 → 28.613 | 1.00× | 0.353 → 0.433 |
| laps | 501.35 → 501.26 | -0.0% | 178176 → 178688 | +0.3% | 9.810 → 9.719 | 1.01× | 0.271 → 0.253 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

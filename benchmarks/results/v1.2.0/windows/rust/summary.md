# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T01:13:13+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 503.85 → 504.09 | +0.0% | 169984 → 171520 | +0.9% | 9.924 → 9.950 | 1.00× | 0.121 → 0.058 |
| fib | 527.99 → 534.98 | +1.3% | 173056 → 174592 | +0.9% | 7.016 → 7.083 | 0.99× | 0.056 → 0.104 |
| primes | 511.35 → 522.18 | +2.1% | 169984 → 171520 | +0.9% | 45.805 → 45.828 | 1.00× | 0.109 → 0.115 |
| laps | 562.00 → 576.10 | +2.5% | 178176 → 179200 | +0.6% | 11.639 → 11.589 | 1.00× | 0.075 → 0.066 |
| utf8 | 513.98 → 524.52 | +2.1% | 187904 → 188416 | +0.3% | 43.076 → 43.106 | 1.00× | 0.257 → 0.413 |
| list | 511.83 → 523.27 | +2.2% | 169984 → 171520 | +0.9% | 6.024 → 5.937 | 1.01× | 0.068 → 0.069 |
| map | 598.23 → 606.76 | +1.4% | 185344 → 186880 | +0.8% | 6.364 → 6.419 | 0.99× | 0.107 → 0.158 |
| strings | 567.10 → 595.43 | +5.0% | 176640 → 177664 | +0.6% | 14.868 → 14.717 | 1.01× | 0.124 → 0.109 |
| gc | 534.98 → 537.14 | +0.4% | 171520 → 173056 | +0.9% | 16.073 → 16.032 | 1.00× | 0.181 → 0.147 |
| inspect | 522.10 → 540.99 | +3.6% | 169984 → 171520 | +0.9% | 6.004 → 5.998 | 1.00× | 0.060 → 0.045 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

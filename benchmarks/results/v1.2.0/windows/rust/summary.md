# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T03:12:09+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 511.91 → 519.80 | +1.5% | 169984 → 169984 | +0.0% | 10.329 → 10.298 | 1.00× | 0.133 → 0.063 |
| fib | 548.47 → 545.03 | -0.6% | 173056 → 173056 | +0.0% | 7.169 → 7.143 | 1.00× | 0.086 → 0.104 |
| primes | 535.00 → 528.55 | -1.2% | 169984 → 170496 | +0.3% | 47.820 → 47.445 | 1.01× | 0.302 → 0.508 |
| laps | 585.92 → 579.91 | -1.0% | 178176 → 178688 | +0.3% | 11.908 → 11.634 | 1.02× | 0.103 → 0.138 |
| utf8 | 545.00 → 541.35 | -0.7% | 187904 → 187904 | +0.0% | 44.871 → 45.142 | 0.99× | 0.361 → 0.741 |
| list | 537.95 → 541.34 | +0.6% | 169984 → 170496 | +0.3% | 6.087 → 6.030 | 1.01× | 0.102 → 0.055 |
| map | 595.69 → 616.11 | +3.4% | 185344 → 185856 | +0.3% | 6.263 → 6.263 | 1.00× | 0.060 → 0.057 |
| strings | 573.83 → 582.58 | +1.5% | 176640 → 176640 | +0.0% | 15.339 → 15.381 | 1.00× | 0.136 → 0.065 |
| gc | 537.88 → 535.35 | -0.5% | 171520 → 171520 | +0.0% | 16.351 → 16.448 | 0.99× | 0.150 → 0.294 |
| inspect | 523.64 → 533.37 | +1.9% | 169984 → 169984 | +0.0% | 6.096 → 6.020 | 1.01× | 0.072 → 0.064 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

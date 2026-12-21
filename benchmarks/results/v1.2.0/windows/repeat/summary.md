# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T02:06:17+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 515.05 → 522.70 | +1.5% | 169984 → 169984 | +0.0% | 9.926 → 9.995 | 0.99× | 0.141 → 0.085 |
| primes | 529.38 → 539.79 | +2.0% | 169984 → 170496 | +0.3% | 45.894 → 45.805 | 1.00× | 0.201 → 0.159 |
| gc | 541.14 → 548.07 | +1.3% | 171520 → 171520 | +0.0% | 16.555 → 16.620 | 1.00× | 0.368 → 0.280 |
| list | 527.36 → 533.66 | +1.2% | 169984 → 170496 | +0.3% | 6.288 → 6.225 | 1.01× | 0.102 → 0.129 |
| inspect | 529.02 → 549.05 | +3.8% | 169984 → 169984 | +0.0% | 6.384 → 6.337 | 1.01× | 0.178 → 0.140 |
| fib | 541.35 → 546.82 | +1.0% | 173056 → 173056 | +0.0% | 7.747 → 7.829 | 0.99× | 0.126 → 0.146 |
| map | 610.59 → 607.92 | -0.4% | 185344 → 185856 | +0.3% | 6.473 → 6.433 | 1.01× | 0.140 → 0.101 |
| strings | 582.51 → 583.43 | +0.2% | 176640 → 176640 | +0.0% | 15.695 → 15.672 | 1.00× | 0.377 → 0.353 |
| utf8 | 550.09 → 535.77 | -2.6% | 187904 → 187904 | +0.0% | 31.619 → 31.768 | 1.00× | 0.344 → 0.377 |
| laps | 630.85 → 624.52 | -1.0% | 178176 → 178688 | +0.3% | 11.831 → 11.533 | 1.03× | 0.204 → 0.232 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

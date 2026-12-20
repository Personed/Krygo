# Default Rust backend comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T18:17:34+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 678.30 → 677.35 | -0.1% | 171520 → 171520 | +0.0% | 20.482 → 12.864 | 1.59× | 0.196 → 0.151 |
| fib | 682.65 → 704.20 | +3.2% | 172544 → 173568 | +0.6% | 10.899 → 10.349 | 1.05× | 0.239 → 0.213 |
| primes | 706.90 → 702.05 | -0.7% | 171520 → 171520 | +0.0% | 54.102 → 53.806 | 1.01× | 0.345 → 0.407 |
| laps | 772.61 → 763.13 | -1.2% | 178176 → 178176 | +0.0% | 25.240 → 25.304 | 1.00× | 0.489 → 0.259 |
| utf8 | 683.28 → 694.82 | +1.7% | 188928 → 188928 | +0.0% | 56.460 → 56.924 | 0.99× | 0.358 → 0.453 |
| list | 694.51 → 686.16 | -1.2% | 172032 → 171520 | -0.3% | 8.029 → 8.016 | 1.00× | 0.081 → 0.074 |
| map | 801.32 → 844.85 | +5.4% | 186368 → 186368 | +0.0% | 9.384 → 9.316 | 1.01× | 0.226 → 0.253 |
| strings | 843.54 → 822.57 | -2.5% | 177152 → 177152 | +0.0% | 20.454 → 20.335 | 1.01× | 0.170 → 0.203 |
| gc | 710.39 → 720.08 | +1.4% | 173056 → 173056 | +0.0% | 21.015 → 21.141 | 0.99× | 0.367 → 0.385 |
| inspect | 676.24 → 700.65 | +3.6% | 171520 → 171008 | -0.3% | 8.329 → 8.382 | 0.99× | 0.156 → 0.185 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

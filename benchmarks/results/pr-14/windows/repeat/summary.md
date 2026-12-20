# Default Rust backend comparison

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T18:15:36+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 692.14 → 697.66 | +0.8% | 171520 → 171520 | +0.0% | 20.943 → 13.290 | 1.58× | 0.201 → 0.257 |
| primes | 704.12 → 714.99 | +1.5% | 171520 → 171520 | +0.0% | 53.767 → 53.772 | 1.00× | 0.170 → 0.258 |
| gc | 706.73 → 717.04 | +1.5% | 173056 → 173056 | +0.0% | 21.019 → 21.256 | 0.99× | 0.254 → 0.332 |
| list | 685.98 → 690.54 | +0.7% | 172032 → 171520 | -0.3% | 8.158 → 8.088 | 1.01× | 0.165 → 0.185 |
| inspect | 685.03 → 692.94 | +1.2% | 171520 → 171008 | -0.3% | 8.028 → 8.010 | 1.00× | 0.140 → 0.120 |
| fib | 694.42 → 700.25 | +0.8% | 172544 → 173568 | +0.6% | 11.101 → 10.466 | 1.06× | 0.268 → 0.203 |
| map | 801.92 → 799.34 | -0.3% | 186368 → 186368 | +0.0% | 8.932 → 8.961 | 1.00× | 0.211 → 0.252 |
| strings | 758.70 → 772.14 | +1.8% | 177152 → 177152 | +0.0% | 20.824 → 20.816 | 1.00× | 0.413 → 0.313 |
| utf8 | 690.31 → 690.93 | +0.1% | 188928 → 188928 | +0.0% | 40.268 → 40.176 | 1.00× | 0.477 → 0.420 |
| laps | 761.12 → 755.50 | -0.7% | 178176 → 178176 | +0.0% | 25.729 → 25.499 | 1.01× | 0.368 → 0.341 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

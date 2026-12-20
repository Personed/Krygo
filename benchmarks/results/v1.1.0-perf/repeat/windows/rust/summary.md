# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:58:09+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 699.64 → 698.64 | -0.1% | 171520 → 171520 | +0.0% | 12.944 → 12.949 | 1.00× | 0.255 → 0.329 |
| fib | 724.82 → 713.76 | -1.5% | 173568 → 173568 | +0.0% | 10.466 → 10.437 | 1.00× | 0.161 → 0.141 |
| primes | 692.27 → 687.00 | -0.8% | 171520 → 171520 | +0.0% | 52.805 → 52.955 | 1.00× | 0.163 → 0.250 |
| laps | 754.67 → 753.46 | -0.2% | 178176 → 178176 | +0.0% | 24.782 → 24.540 | 1.01× | 0.149 → 0.136 |
| utf8 | 702.08 → 690.68 | -1.6% | 188928 → 188928 | +0.0% | 40.085 → 40.241 | 1.00× | 0.247 → 0.260 |
| list | 687.46 → 691.93 | +0.6% | 171520 → 171520 | +0.0% | 7.940 → 7.890 | 1.01× | 0.060 → 0.063 |
| map | 799.24 → 791.85 | -0.9% | 186368 → 186368 | +0.0% | 8.325 → 8.214 | 1.01× | 0.087 → 0.104 |
| strings | 738.41 → 754.08 | +2.1% | 177152 → 177152 | +0.0% | 20.202 → 20.093 | 1.01× | 0.128 → 0.180 |
| gc | 709.55 → 705.76 | -0.5% | 173056 → 173056 | +0.0% | 20.578 → 20.661 | 1.00× | 0.183 → 0.243 |
| inspect | 700.27 → 692.13 | -1.2% | 171008 → 171008 | +0.0% | 8.006 → 7.951 | 1.01× | 0.068 → 0.063 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

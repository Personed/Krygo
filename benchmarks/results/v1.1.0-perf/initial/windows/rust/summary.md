# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

Intel64 Family 6 Model 207 Stepping 2, GenuineIntel · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:54:14+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 697.57 → 681.26 | -2.3% | 171520 → 171520 | +0.0% | 14.177 → 14.155 | 1.00× | 0.606 → 0.644 |
| fib | 883.79 → 812.81 | -8.0% | 173568 → 173568 | +0.0% | 14.016 → 13.799 | 1.02× | 2.582 → 2.940 |
| primes | 776.86 → 773.93 | -0.4% | 171520 → 171520 | +0.0% | 59.159 → 59.643 | 0.99× | 0.236 → 0.589 |
| laps | 753.56 → 762.10 | +1.1% | 178176 → 178176 | +0.0% | 27.462 → 27.774 | 0.99× | 1.617 → 2.044 |
| utf8 | 968.56 → 971.57 | +0.3% | 188928 → 188928 | +0.0% | 52.147 → 54.573 | 0.96× | 5.257 → 4.984 |
| list | 820.48 → 813.26 | -0.9% | 171520 → 171520 | +0.0% | 9.996 → 9.967 | 1.00× | 0.520 → 0.442 |
| map | 931.44 → 952.80 | +2.3% | 186368 → 186368 | +0.0% | 9.604 → 9.507 | 1.01× | 0.191 → 0.319 |
| strings | 757.95 → 749.17 | -1.2% | 177152 → 177152 | +0.0% | 19.385 → 19.420 | 1.00× | 0.169 → 0.238 |
| gc | 703.84 → 709.58 | +0.8% | 173056 → 173056 | +0.0% | 20.994 → 20.829 | 1.01× | 0.252 → 0.155 |
| inspect | 696.52 → 693.02 | -0.5% | 171008 → 171008 | +0.0% | 8.838 → 8.760 | 1.01× | 0.132 → 0.066 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

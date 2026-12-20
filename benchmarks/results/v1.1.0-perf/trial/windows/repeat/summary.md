# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T22:01:41+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 540.77 → 538.80 | -0.4% | 171520 → 171520 | +0.0% | 10.474 → 10.359 | 1.01× | 0.202 → 0.135 |
| primes | 534.01 → 539.53 | +1.0% | 171520 → 171520 | +0.0% | 41.488 → 41.438 | 1.00× | 0.735 → 0.896 |
| gc | 560.47 → 565.15 | +0.8% | 173056 → 173056 | +0.0% | 15.121 → 15.111 | 1.00× | 0.237 → 0.252 |
| list | 538.78 → 548.59 | +1.8% | 171520 → 171520 | +0.0% | 6.707 → 6.680 | 1.00× | 0.156 → 0.141 |
| inspect | 542.14 → 547.44 | +1.0% | 171008 → 171008 | +0.0% | 7.613 → 7.518 | 1.01× | 0.123 → 0.128 |
| fib | 548.41 → 552.83 | +0.8% | 173568 → 173568 | +0.0% | 8.237 → 8.230 | 1.00× | 0.224 → 0.128 |
| map | 613.04 → 605.86 | -1.2% | 186368 → 186368 | +0.0% | 6.231 → 6.188 | 1.01× | 0.097 → 0.112 |
| strings | 530.24 → 541.09 | +2.0% | 177152 → 177152 | +0.0% | 12.387 → 12.400 | 1.00× | 0.147 → 0.267 |
| utf8 | 507.41 → 501.59 | -1.1% | 188928 → 188928 | +0.0% | 23.037 → 22.958 | 1.00× | 0.372 → 0.303 |
| laps | 607.54 → 586.69 | -3.4% | 178176 → 178176 | +0.0% | 17.296 → 17.410 | 0.99× | 0.407 → 0.397 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

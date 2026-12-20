# Default Rust backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T17:35:52+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 622.25 → 510.71 | -17.9% | 170496 → 171520 | +0.6% | 15.079 → 14.323 | 1.05× | 0.257 → 0.181 |
| primes | 473.94 → 423.55 | -10.6% | 170496 → 171520 | +0.6% | 53.224 → 37.998 | 1.40× | 0.561 → 0.404 |
| gc | 493.90 → 443.76 | -10.2% | 172032 → 173056 | +0.6% | 17.590 → 12.227 | 1.44× | 0.347 → 0.284 |
| list | 484.30 → 426.98 | -11.8% | 171008 → 172032 | +0.6% | 4.899 → 4.909 | 1.00× | 0.125 → 0.135 |
| inspect | 467.80 → 420.14 | -10.2% | 170496 → 171520 | +0.6% | 4.872 → 4.841 | 1.01× | 0.085 → 0.062 |
| fib | 485.32 → 428.37 | -11.7% | 171008 → 172544 | +0.9% | 6.284 → 6.279 | 1.00× | 0.141 → 0.156 |
| map | 570.43 → 495.28 | -13.2% | 183808 → 186368 | +1.4% | 5.119 → 4.972 | 1.03× | 0.069 → 0.064 |
| strings | 520.21 → 457.53 | -12.0% | 175104 → 177152 | +1.2% | 13.887 → 11.018 | 1.26× | 0.207 → 0.138 |
| utf8 | 530.04 → 428.01 | -19.3% | 190464 → 188928 | -0.8% | 34.629 → 26.459 | 1.31× | 0.650 → 0.610 |
| laps | 530.42 → 468.99 | -11.6% | 179200 → 178176 | -0.6% | 23.149 → 14.448 | 1.60× | 0.456 → 0.407 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

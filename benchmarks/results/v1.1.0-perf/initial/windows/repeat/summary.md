# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-20T21:51:39+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 449.91 → 444.39 | -1.2% | 171520 → 171520 | +0.0% | 8.567 → 8.568 | 1.00× | 0.156 → 0.167 |
| primes | 448.97 → 451.17 | +0.5% | 171520 → 171520 | +0.0% | 42.369 → 41.934 | 1.01× | 0.812 → 0.578 |
| gc | 465.42 → 474.65 | +2.0% | 173056 → 173056 | +0.0% | 13.007 → 13.123 | 0.99× | 0.146 → 0.179 |
| list | 447.03 → 447.38 | +0.1% | 171520 → 171520 | +0.0% | 4.964 → 4.941 | 1.00× | 0.079 → 0.088 |
| inspect | 446.91 → 454.73 | +1.8% | 171008 → 171008 | +0.0% | 5.082 → 5.077 | 1.00× | 0.051 → 0.045 |
| fib | 444.40 → 450.26 | +1.3% | 173568 → 173568 | +0.0% | 6.127 → 6.099 | 1.00× | 0.096 → 0.114 |
| map | 508.99 → 512.13 | +0.6% | 186368 → 186368 | +0.0% | 5.426 → 5.333 | 1.02× | 0.166 → 0.152 |
| strings | 478.86 → 487.19 | +1.7% | 177152 → 177152 | +0.0% | 12.084 → 12.017 | 1.01× | 0.222 → 0.206 |
| utf8 | 449.41 → 448.89 | -0.1% | 188928 → 188928 | +0.0% | 21.796 → 21.744 | 1.00× | 0.602 → 0.603 |
| laps | 498.25 → 497.31 | -0.2% | 178176 → 178176 | +0.0% | 15.910 → 15.939 | 1.00× | 0.293 → 0.332 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

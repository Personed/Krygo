# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

INTEL(R) XEON(R) PLATINUM 8573C · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T21:51:03+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 294.60 → 292.57 | -0.7% | 363584 → 363584 | +0.0% | 4.597 → 4.609 | 1.00× | 0.018 → 0.024 |
| primes | 299.17 → 298.00 | -0.4% | 363816 → 363816 | +0.0% | 41.378 → 41.385 | 1.00× | 0.062 → 0.060 |
| gc | 308.27 → 309.39 | +0.4% | 365304 → 365304 | +0.0% | 3.918 → 3.905 | 1.00× | 0.036 → 0.029 |
| list | 295.51 → 295.45 | -0.0% | 363672 → 363672 | +0.0% | 0.574 → 0.584 | 0.98× | 0.016 → 0.015 |
| inspect | 295.24 → 295.87 | +0.2% | 363512 → 363512 | +0.0% | 0.573 → 0.559 | 1.02× | 0.021 → 0.012 |
| fib | 296.57 → 298.51 | +0.7% | 365904 → 365904 | +0.0% | 2.560 → 2.560 | 1.00× | 0.023 → 0.018 |
| map | 344.51 → 345.75 | +0.4% | 380832 → 380832 | +0.0% | 0.769 → 0.759 | 1.01× | 0.020 → 0.012 |
| strings | 316.91 → 318.22 | +0.4% | 369952 → 369952 | +0.0% | 6.338 → 6.335 | 1.00× | 0.031 → 0.031 |
| utf8 | 292.06 → 290.82 | -0.4% | 381992 → 381992 | +0.0% | 12.946 → 12.969 | 1.00× | 0.054 → 0.072 |
| laps | 324.63 → 323.73 | -0.3% | 368216 → 368216 | +0.0% | 8.764 → 8.758 | 1.00× | 0.032 → 0.032 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

# Default Rust backend comparison

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-20T21:54:21+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 470.50 → 473.15 | +0.6% | 377600 → 377600 | +0.0% | 9.914 → 10.172 | 0.97× | 0.894 → 0.892 |
| fib | 594.00 → 572.66 | -3.6% | 377600 → 377600 | +0.0% | 7.180 → 7.024 | 1.02× | 1.024 → 1.369 |
| primes | 684.21 → 640.19 | -6.4% | 377600 → 377600 | +0.0% | 53.955 → 48.652 | 1.11× | 6.092 → 4.420 |
| laps | 614.82 → 634.97 | +3.3% | 377680 → 377680 | +0.0% | 19.130 → 20.477 | 0.93× | 1.841 → 1.575 |
| utf8 | 479.37 → 480.46 | +0.2% | 394656 → 394656 | +0.0% | 25.739 → 22.673 | 1.14× | 3.651 → 2.300 |
| list | 540.04 → 513.77 | -4.9% | 377600 → 377600 | +0.0% | 4.957 → 5.430 | 0.91× | 0.979 → 1.133 |
| map | 509.95 → 499.05 | -2.1% | 378016 → 378016 | +0.0% | 5.894 → 4.562 | 1.29× | 2.132 → 1.196 |
| strings | 567.76 → 592.36 | +4.3% | 377600 → 377600 | +0.0% | 17.715 → 16.744 | 1.06× | 1.879 → 1.444 |
| gc | 468.24 → 465.33 | -0.6% | 377600 → 377600 | +0.0% | 9.075 → 9.149 | 0.99× | 0.325 → 0.271 |
| inspect | 361.02 → 358.60 | -0.7% | 377600 → 377600 | +0.0% | 2.655 → 2.617 | 1.01× | 0.272 → 0.257 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

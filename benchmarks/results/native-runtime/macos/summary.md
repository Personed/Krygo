# C11 backend comparison

Baseline `2431e67637dbda441871bdc6407976b414a823af`

Candidate `72f3e04bcc88b18b88f43674223510601f3945ef`

Apple M1 (Virtual) · Darwin 25.6.0 · 3 available CPU(s) · 2026-12-19T20:27:56+00:00

Apple clang version 21.0.0 (clang-2100.1.1.101) · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 121.59 → 118.22 | -2.8% | 33704 → 33704 | +0.0% | 19.797 → 19.506 | 1.01× | 1.899 → 1.322 |
| fib | 104.97 → 122.22 | +16.4% | 33704 → 33704 | +0.0% | 10.300 → 10.783 | 0.96× | 0.649 → 0.713 |
| primes | 99.69 → 101.61 | +1.9% | 33704 → 33704 | +0.0% | 58.061 → 59.087 | 0.98× | 8.979 → 10.241 |
| laps | 248.67 → 229.39 | -7.8% | 50872 → 50872 | +0.0% | 28.424 → 27.188 | 1.05× | 5.553 → 3.690 |
| utf8 | 292.32 → 287.65 | -1.6% | 67144 → 67144 | +0.0% | 33.688 → 35.005 | 0.96× | 5.527 → 6.546 |
| list | 151.08 → 155.40 | +2.9% | 50488 → 50488 | +0.0% | 3.719 → 3.806 | 0.98× | 0.311 → 0.321 |
| map | 154.90 → 169.73 | +9.6% | 50568 → 50568 | +0.0% | 5.542 → 6.349 | 0.87× | 1.072 → 2.080 |
| strings | 244.37 → 249.51 | +2.1% | 50600 → 50600 | +0.0% | 18.501 → 17.505 | 1.06× | 2.594 → 2.143 |
| gc | 190.61 → 219.89 | +15.4% | 50488 → 50488 | +0.0% | 14.662 → 14.543 | 1.01× | 1.202 → 0.994 |
| inspect | 99.46 → 102.12 | +2.7% | 50488 → 50488 | +0.0% | 2.878 → 2.797 | 1.03× | 0.237 → 0.136 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

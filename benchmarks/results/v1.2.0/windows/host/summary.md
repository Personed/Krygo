# C11 backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 4 available CPU(s) · 2026-12-21T00:39:43+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 20 fresh processes per compiler. Each row uses the same source and input with `--target host`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 111.34 → 112.45 | +1.0% | 39936 → 39936 | +0.0% | 17.179 → 17.257 | 1.00× | 0.153 → 0.184 |
| fib | 109.73 → 110.93 | +1.1% | 39936 → 39936 | +0.0% | 11.903 → 11.824 | 1.01× | 0.172 → 0.233 |
| primes | 118.93 → 119.74 | +0.7% | 39936 → 39936 | +0.0% | 65.253 → 65.069 | 1.00× | 0.186 → 0.196 |
| laps | 241.17 → 242.35 | +0.5% | 46080 → 46080 | +0.0% | 33.026 → 33.161 | 1.00× | 0.155 → 0.263 |
| utf8 | 301.65 → 310.77 | +3.0% | 61952 → 61952 | +0.0% | 29.450 → 31.434 | 0.94× | 0.051 → 0.133 |
| list | 185.92 → 185.15 | -0.4% | 44032 → 44032 | +0.0% | 6.378 → 6.346 | 1.01× | 0.173 → 0.064 |
| map | 217.95 → 226.29 | +3.8% | 45568 → 45568 | +0.0% | 6.963 → 6.950 | 1.00× | 0.095 → 0.068 |
| strings | 251.98 → 258.58 | +2.6% | 48128 → 48128 | +0.0% | 21.990 → 18.714 | 1.18× | 0.285 → 0.288 |
| gc | 205.56 → 205.86 | +0.1% | 45568 → 45568 | +0.0% | 33.052 → 33.806 | 0.98× | 0.268 → 0.262 |
| inspect | 164.59 → 165.53 | +0.6% | 43008 → 43008 | +0.0% | 6.365 → 6.371 | 1.00× | 0.082 → 0.078 |

Wall time includes process creation and output capture. Allocation and RSS diagnostics are available on Linux x86-64.

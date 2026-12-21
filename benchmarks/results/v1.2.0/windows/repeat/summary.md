# Default Rust backend comparison

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

Intel64 Family 6 Model 207 Stepping 2, GenuineIntel · Windows 2025Server · 4 available CPU(s) · 2026-12-21T02:23:33+00:00

gcc (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 8 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| race | 609.48 → 613.91 | +0.7% | 169984 → 169984 | +0.0% | 12.532 → 12.549 | 1.00× | 0.060 → 0.094 |
| primes | 622.71 → 627.81 | +0.8% | 169984 → 170496 | +0.3% | 56.239 → 56.278 | 1.00× | 0.167 → 0.220 |
| gc | 641.71 → 646.40 | +0.7% | 171520 → 171520 | +0.0% | 19.570 → 19.645 | 1.00× | 0.147 → 0.156 |
| list | 617.20 → 629.32 | +2.0% | 169984 → 170496 | +0.3% | 7.907 → 7.857 | 1.01× | 0.090 → 0.073 |
| inspect | 631.97 → 632.89 | +0.1% | 169984 → 169984 | +0.0% | 8.042 → 8.015 | 1.00× | 0.094 → 0.068 |
| fib | 645.28 → 649.00 | +0.6% | 173056 → 173056 | +0.0% | 9.708 → 9.680 | 1.00× | 0.066 → 0.080 |
| map | 717.50 → 720.42 | +0.4% | 185344 → 185856 | +0.3% | 8.215 → 8.179 | 1.00× | 0.060 → 0.064 |
| strings | 689.20 → 689.42 | +0.0% | 176640 → 176640 | +0.0% | 17.952 → 17.971 | 1.00× | 0.161 → 0.119 |
| utf8 | 628.27 → 633.33 | +0.8% | 187904 → 187904 | +0.0% | 41.165 → 41.808 | 0.98× | 0.207 → 0.396 |
| laps | 685.86 → 693.45 | +1.1% | 178176 → 178688 | +0.3% | 15.247 → 15.018 | 1.02× | 0.114 → 0.104 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

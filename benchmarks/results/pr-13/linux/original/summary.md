# Default Rust backend comparison

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 4 available CPU(s) · 2026-12-20T17:35:00+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 120 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 385.35 → 337.01 | -12.5% | 362192 → 363552 | +0.4% | 0.846 → 0.846 | 1.00× | 0.011 → 0.011 |
| list | 392.09 → 342.34 | -12.7% | 362512 → 364224 | +0.5% | 0.871 → 0.875 | 0.99× | 0.015 → 0.014 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

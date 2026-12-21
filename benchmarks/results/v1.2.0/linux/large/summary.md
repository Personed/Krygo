# Default Rust backend comparison · 2,097,152 entries

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 4 available CPU(s) · 2026-12-21T03:09:13+00:00

cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0 · rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.16

Median of 40 fresh processes per compiler. Each row uses the same source and input with `--target rust`. Build times are medians of 6 fresh outputs. Lower times are better.

MAD is the median absolute deviation of process times. Percentages show the change from the baseline. Negative values mean a reduction.

| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| inspect | 258.92 → 262.91 | +1.5% | 362048 → 362320 | +0.1% | 1.368 → 1.342 | 1.02× | 0.010 → 0.012 |
| list | 256.25 → 259.57 | +1.3% | 362240 → 362512 | +0.1% | 3.327 → 3.521 | 0.94× | 0.010 → 0.099 |

Build time includes Rust code generation, rustc and linking. Run time includes process startup. RSS samples are collected on Linux x86-64.

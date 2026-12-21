# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-21T01:13:13+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 8.560 | 8.623 | +0.7% |
| check | 17.109 | 17.319 | +1.2% |
| cold | 20.504 | 21.296 | +3.9% |
| unchanged | 9.511 | 9.553 | +0.4% |
| edited | 11.846 | 11.758 | -0.7% |
| last | 11.682 | 11.654 | -0.2% |
| buffer | 12.323 | 12.222 | -0.8% |
| multiple | 12.012 | 11.970 | -0.3% |
| interface | 19.760 | 20.141 | +1.9% |
| symbols | 18.325 | 18.426 | +0.5% |
| tree | 6.860 | 6.845 | -0.2% |

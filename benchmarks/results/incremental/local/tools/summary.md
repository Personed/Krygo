# Package and editor commands

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `031c2bccb292ad5278d9e50816957a9569dfc6cd`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 2026-12-19T21:35:18+00:00

24 local packages, 96 helper functions per package. Median of 40 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 4,052 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 2.100 | 2.106 | +0.3% |
| check | 14.465 | 10.733 | -25.8% |
| cold | 16.378 | 11.915 | -27.3% |
| unchanged | 1.299 | 1.348 | +3.8% |
| edited | 14.690 | 5.897 | -59.9% |
| last | 11.564 | 5.350 | -53.7% |
| buffer | 15.723 | 5.892 | -62.5% |
| multiple | 15.619 | 6.251 | -60.0% |
| interface | 15.495 | 11.302 | -27.1% |
| symbols | 10.356 | 9.922 | -4.2% |
| tree | 1.108 | 1.069 | -3.5% |

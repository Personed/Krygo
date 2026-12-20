# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-20T22:04:32+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 3.445 | 3.355 | -2.6% |
| check | 11.331 | 8.349 | -26.3% |
| cold | 11.102 | 10.058 | -9.4% |
| unchanged | 5.203 | 4.217 | -18.9% |
| edited | 8.111 | 4.762 | -41.3% |
| last | 7.374 | 5.034 | -31.7% |
| buffer | 7.018 | 4.328 | -38.3% |
| multiple | 7.726 | 4.616 | -40.3% |
| interface | 12.123 | 9.791 | -19.2% |
| symbols | 10.176 | 7.952 | -21.9% |
| tree | 6.491 | 6.452 | -0.6% |

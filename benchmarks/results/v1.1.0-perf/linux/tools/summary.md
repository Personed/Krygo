# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 2026-12-20T22:09:57+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 1.294 | 1.299 | +0.4% |
| check | 9.161 | 8.448 | -7.8% |
| cold | 9.729 | 9.518 | -2.2% |
| unchanged | 1.869 | 1.745 | -6.6% |
| edited | 6.081 | 2.304 | -62.1% |
| last | 6.138 | 2.354 | -61.6% |
| buffer | 6.053 | 2.592 | -57.2% |
| multiple | 6.115 | 2.270 | -62.9% |
| interface | 9.946 | 9.134 | -8.2% |
| symbols | 9.722 | 9.166 | -5.7% |
| tree | 1.178 | 1.178 | +0.0% |

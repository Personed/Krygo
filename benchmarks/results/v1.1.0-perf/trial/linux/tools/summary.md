# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 2026-12-20T22:02:44+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 1.124 | 1.131 | +0.6% |
| check | 7.636 | 7.075 | -7.3% |
| cold | 7.979 | 7.782 | -2.5% |
| unchanged | 1.646 | 1.522 | -7.6% |
| edited | 5.058 | 2.002 | -60.4% |
| last | 5.064 | 2.049 | -59.5% |
| buffer | 5.109 | 2.260 | -55.8% |
| multiple | 5.212 | 2.045 | -60.8% |
| interface | 8.458 | 7.882 | -6.8% |
| symbols | 7.523 | 7.159 | -4.8% |
| tree | 0.966 | 0.988 | +2.3% |

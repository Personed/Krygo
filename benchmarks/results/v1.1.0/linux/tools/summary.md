# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 2026-12-20T21:01:05+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 289,412.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 1.354 | 1.313 | -3.1% |
| check | 9.805 | 9.660 | -1.5% |
| cold | 10.369 | 11.975 | +15.5% |
| unchanged | 1.945 | 1.796 | -7.7% |
| edited | 6.216 | 3.656 | -41.2% |
| last | 6.225 | 3.756 | -39.7% |
| buffer | 6.389 | 5.440 | -14.9% |
| multiple | 6.364 | 3.749 | -41.1% |
| interface | 10.703 | 12.953 | +21.0% |
| symbols | 9.582 | 9.398 | -1.9% |
| tree | 1.207 | 1.170 | -3.1% |

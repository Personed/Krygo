# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `feb7ac470b077eed7401328eb5e6196b19dfce59`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-20T22:04:27+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 15.742 | 16.193 | +2.9% |
| check | 31.461 | 26.493 | -15.8% |
| cold | 100.848 | 93.092 | -7.7% |
| unchanged | 18.766 | 16.127 | -14.1% |
| edited | 67.968 | 59.814 | -12.0% |
| last | 40.128 | 22.925 | -42.9% |
| buffer | 26.954 | 21.250 | -21.2% |
| multiple | 28.529 | 19.558 | -31.4% |
| interface | 34.585 | 28.197 | -18.5% |
| symbols | 28.724 | 24.861 | -13.4% |
| tree | 10.188 | 9.959 | -2.2% |

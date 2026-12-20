# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-20T21:01:54+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 289,412.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 4.529 | 4.546 | +0.4% |
| check | 10.122 | 9.016 | -10.9% |
| cold | 12.256 | 13.324 | +8.7% |
| unchanged | 6.481 | 5.814 | -10.3% |
| edited | 9.962 | 7.527 | -24.4% |
| last | 8.846 | 7.349 | -16.9% |
| buffer | 8.632 | 7.387 | -14.4% |
| multiple | 10.579 | 7.559 | -28.5% |
| interface | 13.910 | 16.468 | +18.4% |
| symbols | 10.451 | 9.137 | -12.6% |
| tree | 4.194 | 4.192 | -0.0% |

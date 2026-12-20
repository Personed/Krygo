# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-20T22:10:41+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 4.380 | 4.549 | +3.9% |
| check | 10.786 | 8.592 | -20.3% |
| cold | 12.001 | 10.732 | -10.6% |
| unchanged | 5.632 | 4.263 | -24.3% |
| edited | 9.769 | 6.095 | -37.6% |
| last | 8.642 | 5.827 | -32.6% |
| buffer | 8.633 | 5.768 | -33.2% |
| multiple | 8.723 | 5.378 | -38.4% |
| interface | 11.646 | 9.167 | -21.3% |
| symbols | 9.872 | 8.407 | -14.8% |
| tree | 3.771 | 3.800 | +0.8% |

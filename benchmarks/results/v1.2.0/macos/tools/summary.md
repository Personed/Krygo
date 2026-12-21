# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-21T00:39:56+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 3.849 | 3.993 | +3.7% |
| check | 9.641 | 9.522 | -1.2% |
| cold | 11.410 | 11.884 | +4.2% |
| unchanged | 4.701 | 4.837 | +2.9% |
| edited | 6.591 | 6.030 | -8.5% |
| last | 6.013 | 5.996 | -0.3% |
| buffer | 6.699 | 7.116 | +6.2% |
| multiple | 7.450 | 7.066 | -5.2% |
| interface | 14.235 | 19.378 | +36.1% |
| symbols | 9.465 | 9.151 | -3.3% |
| tree | 3.764 | 3.711 | -1.4% |

# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-21T00:39:43+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 8.848 | 8.921 | +0.8% |
| check | 17.237 | 17.339 | +0.6% |
| cold | 20.458 | 21.151 | +3.4% |
| unchanged | 9.465 | 9.473 | +0.1% |
| edited | 11.860 | 11.729 | -1.1% |
| last | 11.888 | 11.849 | -0.3% |
| buffer | 12.291 | 12.353 | +0.5% |
| multiple | 11.733 | 11.685 | -0.4% |
| interface | 19.868 | 20.482 | +3.1% |
| symbols | 18.797 | 18.854 | +0.3% |
| tree | 6.745 | 6.805 | +0.9% |

# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `f50409b4f6f3cc8814a577bdc9b929cba87bdfd2`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 2026-12-21T00:39:00+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 1.121 | 1.145 | +2.2% |
| check | 7.177 | 7.392 | +3.0% |
| cold | 7.838 | 8.298 | +5.9% |
| unchanged | 1.534 | 1.576 | +2.7% |
| edited | 1.983 | 2.004 | +1.0% |
| last | 1.990 | 2.022 | +1.6% |
| buffer | 2.208 | 2.257 | +2.2% |
| multiple | 1.921 | 1.961 | +2.1% |
| interface | 7.772 | 8.118 | +4.5% |
| symbols | 7.270 | 7.500 | +3.2% |
| tree | 0.987 | 0.989 | +0.2% |

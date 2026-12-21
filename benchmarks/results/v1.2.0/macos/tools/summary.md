# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-21T02:08:36+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 3.229 | 3.210 | -0.6% |
| check | 6.421 | 6.565 | +2.2% |
| cold | 9.114 | 9.308 | +2.1% |
| unchanged | 3.583 | 3.531 | -1.5% |
| edited | 4.590 | 4.647 | +1.2% |
| last | 4.335 | 4.351 | +0.4% |
| buffer | 4.202 | 4.153 | -1.2% |
| multiple | 4.124 | 4.106 | -0.4% |
| interface | 8.380 | 8.529 | +1.8% |
| symbols | 7.190 | 7.164 | -0.4% |
| tree | 2.747 | 2.744 | -0.1% |

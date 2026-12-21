# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-21T03:12:04+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 5.084 | 5.132 | +0.9% |
| check | 10.900 | 11.018 | +1.1% |
| cold | 15.413 | 13.873 | -10.0% |
| unchanged | 6.527 | 6.449 | -1.2% |
| edited | 8.768 | 7.554 | -13.9% |
| last | 8.787 | 8.695 | -1.0% |
| buffer | 6.389 | 6.604 | +3.4% |
| multiple | 6.400 | 6.431 | +0.5% |
| interface | 11.611 | 12.018 | +3.5% |
| symbols | 11.193 | 11.275 | +0.7% |
| tree | 5.225 | 5.156 | -1.3% |

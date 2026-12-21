# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 2026-12-21T03:11:51+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 1.305 | 1.327 | +1.7% |
| check | 8.533 | 8.886 | +4.1% |
| cold | 9.523 | 10.106 | +6.1% |
| unchanged | 1.719 | 1.760 | +2.4% |
| edited | 2.146 | 2.143 | -0.2% |
| last | 2.232 | 2.256 | +1.1% |
| buffer | 2.492 | 2.557 | +2.6% |
| multiple | 2.212 | 2.229 | +0.8% |
| interface | 9.382 | 9.801 | +4.5% |
| symbols | 8.510 | 9.004 | +5.8% |
| tree | 1.156 | 1.150 | -0.4% |

# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 2026-12-21T02:24:21+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 1.302 | 1.333 | +2.4% |
| check | 8.452 | 8.799 | +4.1% |
| cold | 9.345 | 9.867 | +5.6% |
| unchanged | 1.749 | 1.793 | +2.5% |
| edited | 2.166 | 2.193 | +1.2% |
| last | 2.227 | 2.254 | +1.2% |
| buffer | 2.501 | 2.572 | +2.8% |
| multiple | 2.260 | 2.240 | -0.9% |
| interface | 9.374 | 9.891 | +5.5% |
| symbols | 8.555 | 9.084 | +6.2% |
| tree | 1.148 | 1.169 | +1.8% |

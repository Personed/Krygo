# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-21T02:25:10+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 6.603 | 6.637 | +0.5% |
| check | 13.627 | 13.659 | +0.2% |
| cold | 18.744 | 18.848 | +0.6% |
| unchanged | 7.594 | 7.704 | +1.4% |
| edited | 10.307 | 10.247 | -0.6% |
| last | 10.305 | 10.265 | -0.4% |
| buffer | 10.298 | 10.282 | -0.2% |
| multiple | 10.031 | 9.985 | -0.5% |
| interface | 16.650 | 16.722 | +0.4% |
| symbols | 14.302 | 14.482 | +1.3% |
| tree | 5.589 | 5.572 | -0.3% |

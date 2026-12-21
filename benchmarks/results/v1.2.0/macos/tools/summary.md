# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `569470c5fb6be18406726319ec0a7e364ebe163c`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-21T02:25:51+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 4.711 | 4.815 | +2.2% |
| check | 8.407 | 9.348 | +11.2% |
| cold | 12.093 | 12.138 | +0.4% |
| unchanged | 4.292 | 4.256 | -0.8% |
| edited | 6.174 | 6.059 | -1.9% |
| last | 6.442 | 6.520 | +1.2% |
| buffer | 6.574 | 6.305 | -4.1% |
| multiple | 6.254 | 6.225 | -0.5% |
| interface | 8.445 | 8.571 | +1.5% |
| symbols | 9.140 | 8.817 | -3.5% |
| tree | 4.377 | 4.948 | +13.0% |

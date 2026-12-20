# Package and editor commands

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-20T08:11:37+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 3.668 | 3.725 | +1.6% |
| check | 13.737 | 13.504 | -1.7% |
| cold | 15.295 | 15.306 | +0.1% |
| unchanged | 5.406 | 5.447 | +0.8% |
| edited | 9.521 | 9.553 | +0.3% |
| last | 9.664 | 9.580 | -0.9% |
| buffer | 8.540 | 8.614 | +0.9% |
| multiple | 8.754 | 8.757 | +0.0% |
| interface | 12.502 | 12.354 | -1.2% |
| symbols | 10.003 | 9.958 | -0.4% |
| tree | 2.716 | 2.712 | -0.1% |

# Package and editor commands

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-20T18:17:38+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 7.510 | 7.456 | -0.7% |
| check | 15.005 | 12.786 | -14.8% |
| cold | 15.292 | 14.413 | -5.8% |
| unchanged | 7.622 | 8.035 | +5.4% |
| edited | 11.914 | 11.936 | +0.2% |
| last | 12.599 | 12.738 | +1.1% |
| buffer | 11.312 | 12.559 | +11.0% |
| multiple | 10.458 | 10.087 | -3.6% |
| interface | 16.705 | 15.623 | -6.5% |
| symbols | 11.905 | 12.398 | +4.1% |
| tree | 4.714 | 4.422 | -6.2% |

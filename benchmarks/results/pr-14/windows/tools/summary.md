# Package and editor commands

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-20T18:17:34+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 13.277 | 13.111 | -1.3% |
| check | 28.316 | 28.636 | +1.1% |
| cold | 32.072 | 32.598 | +1.6% |
| unchanged | 17.131 | 16.959 | -1.0% |
| edited | 24.549 | 24.063 | -2.0% |
| last | 24.347 | 24.371 | +0.1% |
| buffer | 25.340 | 25.381 | +0.2% |
| multiple | 24.826 | 25.383 | +2.2% |
| interface | 32.858 | 32.412 | -1.4% |
| symbols | 28.944 | 28.714 | -0.8% |
| tree | 10.152 | 10.187 | +0.3% |

# Package and editor commands

Baseline `79289b99625a3c0394d971b100ee22a54bd3406d`

Candidate `aed98be6baab133fcb48c8ac28b472285bcb9727`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 2026-12-20T18:15:25+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 0.941 | 0.931 | -1.0% |
| check | 5.859 | 5.836 | -0.4% |
| cold | 6.127 | 6.138 | +0.2% |
| unchanged | 1.341 | 1.337 | -0.3% |
| edited | 3.887 | 3.887 | +0.0% |
| last | 3.937 | 3.930 | -0.2% |
| buffer | 3.892 | 3.873 | -0.5% |
| multiple | 4.211 | 4.146 | -1.5% |
| interface | 6.265 | 6.251 | -0.2% |
| symbols | 5.480 | 5.517 | +0.7% |
| tree | 0.831 | 0.841 | +1.1% |

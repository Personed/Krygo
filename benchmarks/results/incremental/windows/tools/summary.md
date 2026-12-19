# Package and editor commands

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `f927e329963c0e883a61a2e38f25339d46456ee7`

Intel64 Family 6 Model 207 Stepping 2, GenuineIntel · Windows 2025Server · 2026-12-19T21:39:56+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 4,052 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 11.613 | 10.053 | -13.4% |
| check | 38.972 | 27.989 | -28.2% |
| cold | 42.487 | 32.058 | -24.5% |
| unchanged | 14.082 | 11.841 | -15.9% |
| edited | 41.695 | 22.461 | -46.1% |
| last | 45.951 | 22.369 | -51.3% |
| buffer | 40.788 | 22.044 | -46.0% |
| multiple | 41.236 | 22.176 | -46.2% |
| interface | 41.369 | 31.843 | -23.0% |
| symbols | 33.812 | 26.967 | -20.2% |
| tree | 9.025 | 8.216 | -9.0% |

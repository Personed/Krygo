# Package and editor commands

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `f927e329963c0e883a61a2e38f25339d46456ee7`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-19T21:39:25+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 4,052 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 6.150 | 4.742 | -22.9% |
| check | 22.481 | 18.421 | -18.1% |
| cold | 15.238 | 13.926 | -8.6% |
| unchanged | 8.143 | 7.809 | -4.1% |
| edited | 14.819 | 9.370 | -36.8% |
| last | 17.030 | 10.033 | -41.1% |
| buffer | 16.684 | 10.659 | -36.1% |
| multiple | 16.004 | 10.231 | -36.1% |
| interface | 17.022 | 15.305 | -10.1% |
| symbols | 20.173 | 16.745 | -17.0% |
| tree | 6.064 | 5.837 | -3.7% |

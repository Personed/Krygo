# Package and editor commands

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-19T22:11:53+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 4.344 | 4.371 | +0.6% |
| check | 13.090 | 12.986 | -0.8% |
| cold | 15.954 | 15.768 | -1.2% |
| unchanged | 6.399 | 6.421 | +0.3% |
| edited | 11.326 | 11.199 | -1.1% |
| last | 11.345 | 11.251 | -0.8% |
| buffer | 10.921 | 10.735 | -1.7% |
| multiple | 10.700 | 10.672 | -0.3% |
| interface | 15.391 | 15.198 | -1.3% |
| symbols | 12.335 | 12.279 | -0.5% |
| tree | 4.378 | 4.493 | +2.6% |

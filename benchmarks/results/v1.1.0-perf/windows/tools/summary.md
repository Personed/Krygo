# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `8d1573809507038b6492637fea609d247887dcd8`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-20T22:11:02+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 12.529 | 12.466 | -0.5% |
| check | 26.500 | 21.980 | -17.1% |
| cold | 30.806 | 26.790 | -13.0% |
| unchanged | 15.617 | 13.717 | -12.2% |
| edited | 23.402 | 16.786 | -28.3% |
| last | 23.642 | 16.892 | -28.6% |
| buffer | 23.758 | 17.279 | -27.3% |
| multiple | 23.494 | 16.778 | -28.6% |
| interface | 30.943 | 25.328 | -18.1% |
| symbols | 27.089 | 23.247 | -14.2% |
| tree | 9.468 | 9.285 | -1.9% |

# Package and editor commands

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-19T22:11:27+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 6.672 | 6.718 | +0.7% |
| check | 19.663 | 19.505 | -0.8% |
| cold | 22.511 | 22.365 | -0.6% |
| unchanged | 8.113 | 8.040 | -0.9% |
| edited | 18.078 | 17.866 | -1.2% |
| last | 15.287 | 15.346 | +0.4% |
| buffer | 16.137 | 15.994 | -0.9% |
| multiple | 16.338 | 16.109 | -1.4% |
| interface | 22.339 | 22.171 | -0.8% |
| symbols | 20.045 | 19.916 | -0.6% |
| tree | 6.498 | 6.549 | +0.8% |

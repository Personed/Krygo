# Package and editor commands

Baseline `792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40`

Candidate `bb15542136bef22b1ad8c91c83d2314a51d6ab30`

AMD EPYC 9V45 96-Core Processor · Linux 7.0.0-1024-azure · 2026-12-19T22:10:40+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 0.959 | 0.967 | +0.9% |
| check | 8.763 | 8.715 | -0.6% |
| cold | 9.158 | 9.120 | -0.4% |
| unchanged | 1.352 | 1.352 | +0.0% |
| edited | 5.668 | 5.691 | +0.4% |
| last | 5.517 | 5.544 | +0.5% |
| buffer | 5.466 | 5.477 | +0.2% |
| multiple | 5.888 | 5.940 | +0.9% |
| interface | 9.350 | 9.436 | +0.9% |
| symbols | 8.016 | 8.087 | +0.9% |
| tree | 0.830 | 0.835 | +0.7% |

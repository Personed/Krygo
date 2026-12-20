# Package and editor commands

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-20T16:35:08+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 12.842 | 12.852 | +0.1% |
| check | 31.646 | 27.415 | -13.4% |
| cold | 36.343 | 33.324 | -8.3% |
| unchanged | 15.973 | 15.931 | -0.3% |
| edited | 28.091 | 25.351 | -9.8% |
| last | 28.222 | 25.312 | -10.3% |
| buffer | 28.306 | 25.636 | -9.4% |
| multiple | 28.668 | 25.446 | -11.2% |
| interface | 37.336 | 32.861 | -12.0% |
| symbols | 31.133 | 27.436 | -11.9% |
| tree | 9.546 | 9.570 | +0.3% |

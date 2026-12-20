# Package and editor commands

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

AMD EPYC 7763 64-Core Processor · Linux 7.0.0-1024-azure · 2026-12-20T16:33:53+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 1.318 | 1.320 | +0.2% |
| check | 13.812 | 9.568 | -30.7% |
| cold | 14.409 | 10.033 | -30.4% |
| unchanged | 1.866 | 1.837 | -1.6% |
| edited | 8.663 | 6.324 | -27.0% |
| last | 8.593 | 6.299 | -26.7% |
| buffer | 8.488 | 6.313 | -25.6% |
| multiple | 8.859 | 6.404 | -27.7% |
| interface | 14.588 | 10.288 | -29.5% |
| symbols | 12.747 | 8.935 | -29.9% |
| tree | 1.158 | 1.160 | +0.1% |

# Package and editor commands

Baseline `44c13d90e93b9c3d855f66aafb59937e410596dd`

Candidate `11e11e805f39724e0538b0bcccc3b994a9201dc7`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-20T16:33:51+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 3.244 | 3.331 | +2.7% |
| check | 11.459 | 9.320 | -18.7% |
| cold | 12.869 | 10.730 | -16.6% |
| unchanged | 4.709 | 4.644 | -1.4% |
| edited | 8.732 | 7.339 | -16.0% |
| last | 8.940 | 7.605 | -14.9% |
| buffer | 9.268 | 7.987 | -13.8% |
| multiple | 9.897 | 8.314 | -16.0% |
| interface | 12.400 | 10.472 | -15.5% |
| symbols | 10.615 | 8.999 | -15.2% |
| tree | 3.041 | 3.017 | -0.8% |

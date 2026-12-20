# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-20T21:58:17+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 5.551 | 5.754 | +3.7% |
| check | 10.855 | 8.836 | -18.6% |
| cold | 12.784 | 11.772 | -7.9% |
| unchanged | 6.722 | 5.442 | -19.0% |
| edited | 9.412 | 6.128 | -34.9% |
| last | 9.594 | 6.315 | -34.2% |
| buffer | 9.586 | 6.371 | -33.5% |
| multiple | 9.431 | 6.049 | -35.9% |
| interface | 12.784 | 10.320 | -19.3% |
| symbols | 10.571 | 9.364 | -11.4% |
| tree | 4.378 | 4.332 | -1.1% |

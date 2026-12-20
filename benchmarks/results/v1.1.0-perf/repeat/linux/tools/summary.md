# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

INTEL(R) XEON(R) PLATINUM 8573C · Linux 7.0.0-1024-azure · 2026-12-20T21:56:43+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 0.914 | 0.948 | +3.7% |
| check | 7.918 | 6.934 | -12.4% |
| cold | 8.384 | 7.921 | -5.5% |
| unchanged | 1.278 | 1.239 | -3.1% |
| edited | 5.368 | 2.053 | -61.8% |
| last | 5.338 | 2.160 | -59.5% |
| buffer | 5.278 | 2.343 | -55.6% |
| multiple | 5.762 | 2.119 | -63.2% |
| interface | 9.477 | 8.245 | -13.0% |
| symbols | 8.374 | 7.690 | -8.2% |
| tree | 0.820 | 0.849 | +3.6% |

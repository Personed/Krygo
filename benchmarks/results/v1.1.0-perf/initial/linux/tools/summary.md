# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 2026-12-20T21:53:16+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 1.442 | 1.436 | -0.4% |
| check | 9.676 | 8.907 | -7.9% |
| cold | 10.044 | 9.814 | -2.3% |
| unchanged | 2.099 | 1.931 | -8.0% |
| edited | 6.416 | 2.458 | -61.7% |
| last | 6.326 | 2.471 | -60.9% |
| buffer | 6.329 | 2.745 | -56.6% |
| multiple | 6.442 | 2.425 | -62.4% |
| interface | 10.378 | 9.567 | -7.8% |
| symbols | 9.484 | 8.988 | -5.2% |
| tree | 1.264 | 1.231 | -2.5% |

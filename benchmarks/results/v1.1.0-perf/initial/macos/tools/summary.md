# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-20T21:54:21+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 5.995 | 6.560 | +9.4% |
| check | 16.074 | 10.959 | -31.8% |
| cold | 14.040 | 12.770 | -9.0% |
| unchanged | 6.947 | 5.492 | -20.9% |
| edited | 10.597 | 6.369 | -39.9% |
| last | 11.037 | 7.150 | -35.2% |
| buffer | 9.998 | 6.302 | -37.0% |
| multiple | 9.826 | 6.194 | -37.0% |
| interface | 13.411 | 10.479 | -21.9% |
| symbols | 12.107 | 10.597 | -12.5% |
| tree | 6.703 | 6.584 | -1.8% |

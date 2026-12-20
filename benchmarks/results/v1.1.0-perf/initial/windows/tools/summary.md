# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `f334d65144823142ce26b0e6b080dbb4ba3693bc`

Intel64 Family 6 Model 207 Stepping 2, GenuineIntel · Windows 2025Server · 2026-12-20T21:54:14+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 11.094 | 11.014 | -0.7% |
| check | 25.874 | 22.155 | -14.4% |
| cold | 30.171 | 26.539 | -12.0% |
| unchanged | 12.963 | 11.971 | -7.6% |
| edited | 21.238 | 14.792 | -30.4% |
| last | 21.869 | 14.846 | -32.1% |
| buffer | 21.649 | 15.891 | -26.6% |
| multiple | 21.709 | 15.194 | -30.0% |
| interface | 30.811 | 25.449 | -17.4% |
| symbols | 25.973 | 23.108 | -11.0% |
| tree | 8.916 | 8.728 | -2.1% |

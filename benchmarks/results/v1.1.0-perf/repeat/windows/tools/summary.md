# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `9ca76068a4b0647babbd50c77c094f5a6e7e2f0c`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-20T21:58:09+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 22,930.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 13.022 | 12.810 | -1.6% |
| check | 27.308 | 22.792 | -16.5% |
| cold | 32.187 | 27.307 | -15.2% |
| unchanged | 15.806 | 13.887 | -12.1% |
| edited | 24.380 | 17.144 | -29.7% |
| last | 24.601 | 17.444 | -29.1% |
| buffer | 24.096 | 17.913 | -25.7% |
| multiple | 23.958 | 17.510 | -26.9% |
| interface | 32.852 | 26.683 | -18.8% |
| symbols | 28.016 | 24.571 | -12.3% |
| tree | 9.692 | 9.533 | -1.6% |

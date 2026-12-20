# Package and editor commands

Baseline `f2095de4580f72f5a2ef22f4431d3105113908b9`

Candidate `88921cdf547d30236b995cf754df9736ecf1cd73`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-20T21:00:56+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 289,412.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 7.313 | 7.236 | -1.1% |
| check | 17.794 | 16.979 | -4.6% |
| cold | 19.937 | 20.517 | +2.9% |
| unchanged | 8.667 | 7.808 | -9.9% |
| edited | 14.583 | 11.067 | -24.1% |
| last | 14.843 | 11.237 | -24.3% |
| buffer | 14.903 | 13.173 | -11.6% |
| multiple | 15.089 | 11.159 | -26.0% |
| interface | 20.806 | 21.011 | +1.0% |
| symbols | 17.688 | 16.547 | -6.5% |
| tree | 5.933 | 5.778 | -2.6% |

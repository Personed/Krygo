# Package and editor commands

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-20T17:38:14+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 5.820 | 5.099 | -12.4% |
| check | 14.189 | 13.475 | -5.0% |
| cold | 14.886 | 15.187 | +2.0% |
| unchanged | 7.254 | 7.149 | -1.4% |
| edited | 9.243 | 9.024 | -2.4% |
| last | 9.124 | 8.854 | -3.0% |
| buffer | 9.962 | 9.390 | -5.7% |
| multiple | 9.351 | 8.889 | -4.9% |
| interface | 12.568 | 12.158 | -3.3% |
| symbols | 9.887 | 9.841 | -0.5% |
| tree | 4.400 | 4.467 | +1.5% |

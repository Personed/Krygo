# Package and editor commands

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-20T17:37:47+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 9.271 | 9.166 | -1.1% |
| check | 23.048 | 22.289 | -3.3% |
| cold | 27.604 | 28.084 | +1.7% |
| unchanged | 13.724 | 13.601 | -0.9% |
| edited | 22.443 | 21.765 | -3.0% |
| last | 22.758 | 22.092 | -2.9% |
| buffer | 22.151 | 21.154 | -4.5% |
| multiple | 24.149 | 23.382 | -3.2% |
| interface | 29.125 | 28.622 | -1.7% |
| symbols | 24.838 | 24.641 | -0.8% |
| tree | 8.923 | 8.982 | +0.7% |

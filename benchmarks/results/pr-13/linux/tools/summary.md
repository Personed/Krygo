# Package and editor commands

Baseline `8effbd07b3a1e4e2b0913b816d2af47060ce81dc`

Candidate `d82513da84ac01270cb2a52787cd1ef758836259`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 2026-12-20T17:36:53+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 0.683 | 0.696 | +1.9% |
| check | 6.244 | 5.924 | -5.1% |
| cold | 6.514 | 6.178 | -5.2% |
| unchanged | 0.980 | 0.965 | -1.6% |
| edited | 3.898 | 3.591 | -7.9% |
| last | 3.902 | 3.565 | -8.6% |
| buffer | 3.871 | 3.547 | -8.4% |
| multiple | 4.014 | 3.686 | -8.2% |
| interface | 6.724 | 6.371 | -5.2% |
| symbols | 5.679 | 5.807 | +2.3% |
| tree | 0.636 | 0.638 | +0.3% |

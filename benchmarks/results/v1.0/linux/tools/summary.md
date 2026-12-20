# Package and editor commands

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

Intel(R) Xeon(R) 6973P-C · Linux 7.0.0-1024-azure · 2026-12-20T08:10:43+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 0.671 | 0.664 | -1.0% |
| check | 8.408 | 8.360 | -0.6% |
| cold | 8.720 | 8.790 | +0.8% |
| unchanged | 0.948 | 0.939 | -1.0% |
| edited | 5.437 | 5.386 | -0.9% |
| last | 5.266 | 5.281 | +0.3% |
| buffer | 5.203 | 5.162 | -0.8% |
| multiple | 5.436 | 5.403 | -0.6% |
| interface | 9.090 | 9.218 | +1.4% |
| symbols | 7.435 | 7.415 | -0.3% |
| tree | 0.603 | 0.600 | -0.5% |

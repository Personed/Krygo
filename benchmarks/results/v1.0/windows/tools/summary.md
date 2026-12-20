# Package and editor commands

Baseline `4ad6f62369aa880a8036e6e896b21d0dbb7dc58c`

Candidate `e92498d6ebc7aeb23baa5021c1ada2b91317412f`

AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-20T08:12:24+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 9,083 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 13.013 | 13.007 | -0.0% |
| check | 32.955 | 32.753 | -0.6% |
| cold | 36.172 | 36.452 | +0.8% |
| unchanged | 16.057 | 16.030 | -0.2% |
| edited | 27.291 | 27.519 | +0.8% |
| last | 27.510 | 27.260 | -0.9% |
| buffer | 27.338 | 27.482 | +0.5% |
| multiple | 27.812 | 28.113 | +1.1% |
| interface | 37.724 | 37.370 | -0.9% |
| symbols | 31.943 | 31.588 | -1.1% |
| tree | 9.887 | 9.787 | -1.0% |

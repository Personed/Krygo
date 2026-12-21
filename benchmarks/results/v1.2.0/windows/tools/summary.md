# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `bbdb8f92473af16cb504921fd180e58813efac0f`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-21T03:12:09+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 8.938 | 9.039 | +1.1% |
| check | 17.845 | 18.025 | +1.0% |
| cold | 22.098 | 22.404 | +1.4% |
| unchanged | 10.204 | 10.166 | -0.4% |
| edited | 12.537 | 12.580 | +0.3% |
| last | 12.660 | 12.626 | -0.3% |
| buffer | 13.014 | 12.947 | -0.5% |
| multiple | 12.737 | 12.658 | -0.6% |
| interface | 20.979 | 21.163 | +0.9% |
| symbols | 19.274 | 19.434 | +0.8% |
| tree | 7.237 | 7.284 | +0.7% |

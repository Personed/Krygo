# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-21T02:09:12+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 9.729 | 9.781 | +0.5% |
| check | 19.019 | 19.467 | +2.4% |
| cold | 23.279 | 23.663 | +1.6% |
| unchanged | 10.559 | 10.616 | +0.5% |
| edited | 13.544 | 13.533 | -0.1% |
| last | 13.499 | 13.584 | +0.6% |
| buffer | 14.476 | 14.533 | +0.4% |
| multiple | 13.994 | 13.941 | -0.4% |
| interface | 29.872 | 30.330 | +1.5% |
| symbols | 24.724 | 23.036 | -6.8% |
| tree | 8.313 | 8.253 | -0.7% |

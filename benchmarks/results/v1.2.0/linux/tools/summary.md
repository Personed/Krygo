# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `cf6c8f2198de311367814fd22af9d2369cca0010`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 2026-12-21T02:07:06+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 0.706 | 0.719 | +1.9% |
| check | 5.047 | 5.515 | +9.3% |
| cold | 5.777 | 6.268 | +8.5% |
| unchanged | 0.932 | 0.943 | +1.3% |
| edited | 1.201 | 1.207 | +0.5% |
| last | 1.270 | 1.276 | +0.5% |
| buffer | 1.456 | 1.489 | +2.3% |
| multiple | 1.259 | 1.262 | +0.3% |
| interface | 5.708 | 6.163 | +8.0% |
| symbols | 5.221 | 5.892 | +12.9% |
| tree | 0.654 | 0.660 | +0.9% |

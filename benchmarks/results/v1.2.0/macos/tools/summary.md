# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-21T01:13:45+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 4.769 | 4.641 | -2.7% |
| check | 9.223 | 9.386 | +1.8% |
| cold | 11.153 | 11.873 | +6.5% |
| unchanged | 5.687 | 5.584 | -1.8% |
| edited | 6.123 | 6.443 | +5.2% |
| last | 7.222 | 6.915 | -4.3% |
| buffer | 6.560 | 6.246 | -4.8% |
| multiple | 6.418 | 6.546 | +2.0% |
| interface | 11.443 | 11.689 | +2.1% |
| symbols | 11.979 | 10.633 | -11.2% |
| tree | 4.432 | 4.471 | +0.9% |

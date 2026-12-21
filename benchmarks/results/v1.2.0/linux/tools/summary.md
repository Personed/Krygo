# Package and editor commands

Baseline `e4d6d2234defff1e7d7df68f0929e595ad69afde`

Candidate `dcb05b772de78e715b9b612211f158f7699d3e05`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 2026-12-21T01:12:19+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 5,140 → 5,140.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 1.144 | 1.149 | +0.4% |
| check | 7.336 | 7.548 | +2.9% |
| cold | 8.476 | 8.783 | +3.6% |
| unchanged | 1.541 | 1.570 | +1.9% |
| edited | 1.976 | 1.994 | +0.9% |
| last | 2.073 | 2.081 | +0.4% |
| buffer | 2.294 | 2.331 | +1.6% |
| multiple | 2.058 | 2.069 | +0.5% |
| interface | 8.355 | 8.729 | +4.5% |
| symbols | 7.706 | 7.922 | +2.8% |
| tree | 1.142 | 1.142 | -0.0% |

# Package and editor commands

Baseline `e98e50091b29d4b8cd92c88cf489fde11eb7a49a`

Candidate `f927e329963c0e883a61a2e38f25339d46456ee7`

AMD EPYC 9V74 80-Core Processor · Linux 7.0.0-1024-azure · 2026-12-19T21:38:00+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. Both compilers use separate incremental caches for cold, unchanged and all edit cases. Check runs without a cache. Edited and last change the first and last transitive module. Buffer edits the root on stdin. Multiple changes both leaves. Interface renames a public function. Lower times are better.

Cold cache bytes on disk 4,052 → 9,083.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 1.154 | 1.105 | -4.3% |
| check | 17.180 | 12.190 | -29.0% |
| cold | 17.481 | 12.414 | -29.0% |
| unchanged | 1.541 | 1.645 | +6.8% |
| edited | 17.704 | 7.644 | -56.8% |
| last | 18.072 | 7.584 | -58.0% |
| buffer | 18.038 | 7.520 | -58.3% |
| multiple | 17.839 | 7.798 | -56.3% |
| interface | 17.694 | 12.839 | -27.4% |
| symbols | 11.709 | 10.652 | -9.0% |
| tree | 1.003 | 0.973 | -3.0% |

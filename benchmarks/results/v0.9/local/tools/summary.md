# Package and editor commands

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `d699df078a04db04ab10f07ccf97f5611608ead5`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 2026-12-19T21:00:23+00:00

24 local packages, 96 helper functions per package. Median of 40 fresh processes per command after one warm-up. Times include launch and output capture. The baseline always runs a full check. The candidate uses an incremental cache only in the unchanged and edited rows. Each edit changes one imported helper, alternating two valid versions. Symbols and tree are new commands.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 2.091 | 2.206 | +5.5% |
| check | 15.329 | 15.347 | +0.1% |
| unchanged | 15.033 | 2.530 | -83.2% |
| edited | 15.199 | 16.309 | +7.3% |
| symbols | — | 10.832 | — |
| tree | — | 1.191 | — |

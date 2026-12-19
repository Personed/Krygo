# Package and editor commands

Baseline `2431e67637dbda441871bdc6407976b414a823af`

Candidate `d699df078a04db04ab10f07ccf97f5611608ead5`

AMD EPYC 9V45 96-Core Processor · Linux 6.18.64 · 2026-12-19T21:01:17+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. The baseline always runs a full check. The candidate uses an incremental cache only in the unchanged and edited rows. Each edit changes one imported helper, alternating two valid versions. Symbols and tree are new commands.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 1.942 | 2.260 | +16.4% |
| check | 17.314 | 15.570 | -10.1% |
| unchanged | 15.651 | 2.707 | -82.7% |
| edited | 15.025 | 16.040 | +6.8% |
| symbols | — | 10.547 | — |
| tree | — | 1.971 | — |

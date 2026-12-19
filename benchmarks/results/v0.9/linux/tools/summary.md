# Package and editor commands

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07`

Intel(R) Xeon(R) 6975P-C · Linux 7.0.0-1021-aws · 2026-12-19T21:03:00+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. The baseline always runs a full check. The candidate uses an incremental cache only in the unchanged and edited rows. Each edit changes one imported helper, alternating two valid versions. Symbols and tree are new commands.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 0.695 | 0.706 | +1.6% |
| check | 11.086 | 11.117 | +0.3% |
| unchanged | 11.040 | 0.937 | -91.5% |
| edited | 11.189 | 11.522 | +3.0% |
| symbols | — | 8.132 | — |
| tree | — | 0.657 | — |

# Package and editor commands

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07`

Apple M1 (Virtual) · Darwin 25.6.0 · 2026-12-19T21:03:42+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. The baseline always runs a full check. The candidate uses an incremental cache only in the unchanged and edited rows. Each edit changes one imported helper, alternating two valid versions. Symbols and tree are new commands.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 7.132 | 6.784 | -4.9% |
| check | 19.835 | 19.205 | -3.2% |
| unchanged | 19.216 | 8.465 | -55.9% |
| edited | 16.049 | 17.265 | +7.6% |
| symbols | — | 16.906 | — |
| tree | — | 6.734 | — |

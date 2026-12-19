# Package and editor commands

Baseline `4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73`

Candidate `f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07`

AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD · Windows 2025Server · 2026-12-19T21:03:28+00:00

24 local packages, 96 helper functions per package. Median of 20 fresh processes per command after one warm-up. Times include launch and output capture. The baseline always runs a full check. The candidate uses an incremental cache only in the unchanged and edited rows. Each edit changes one imported helper, alternating two valid versions. Symbols and tree are new commands.

| Command | Base ms | Candidate ms | Time change |
| --- | ---: | ---: | ---: |
| info | 9.454 | 9.478 | +0.2% |
| check | 34.393 | 35.027 | +1.8% |
| unchanged | 35.107 | 12.855 | -63.4% |
| edited | 33.977 | 37.480 | +10.3% |
| symbols | — | 28.094 | — |
| tree | — | 7.749 | — |

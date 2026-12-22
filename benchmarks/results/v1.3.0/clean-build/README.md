# Clean build confirmations before the Apple Silicon adjustment

[Raw measurements and artifact digests](samples.json) · [Build protocol](../../incremental/rebuild.py) · [First run](https://github.com/Personed/Krygo/actions/runs/50975612277) · [Independent checks](https://github.com/Personed/Krygo/actions/runs/50986907721)

The first run tested `e651a99`. Publishing the results in `1fe4e56` left all three compiler binaries byte-identical. Both used 16 release codegen units for Krygo and six for production dependencies. Each cell compares four alternating clean release build pairs against v1.2.0 on the same runner after discarding a warm-up pair. Each build used a fresh target directory, Rust 1.100.1, an offline dependency cache and the repository lockfile.

| Platform | First run | Independent check | Extra check |
| --- | ---: | ---: | ---: |
| Linux x86-64 | 5.012 → 5.417 s (+8.1%) | 7.127 → 7.691 s (+7.9%) | — |
| Windows x86-64 | 17.489 → 16.837 s (−3.7%) | 14.154 → 18.498 s (+30.7%) | [11.924 → 12.560 s (+5.3%)](https://github.com/Personed/Krygo/actions/runs/50986907721/job/157417225585) |
| macOS ARM64 | 9.558 → 10.733 s (+12.3%) | 10.498 → 11.631 s (+10.8%) | [10.645 → 11.923 s (+12.0%)](https://github.com/Personed/Krygo/actions/runs/50986907721/job/157422396976) |

Windows exceeded the warning threshold on one runner. All three macOS runners exceeded it, with the candidate slower in 10 of 12 pairs. Earlier macOS comparisons with six codegen units measured [+7.8%](../README.md#compiler) and [+4.7%](../follow-up/README.md#compiler). Those measurements used earlier revisions on different machines, so they cannot isolate the cost of partitioning.

The follow-up keeps 16 units for the Linux and Windows compiler and restores six for Cargo builds targeting Apple Silicon from this checkout. The target setting also applies to development builds on that target. The clean-build comparison uses a separate worktree outside the candidate on macOS to prevent Cargo from picking up its parent directory's settings. Each series stays separate.

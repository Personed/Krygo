# Local clean compiler build profile study

This focused study changes only the `krygo` package's release codegen units from 6 to 16, retaining size optimization (`opt-level = "s"`), six codegen units for dependencies, and the existing separate dependency speed profile. More LLVM partitions give the larger 1.3 compiler additional parallel work without changing language semantics or generated program settings. No other changes from the final PR are included in these measurements.

## Methods

- Linux x86-64, kernel 6.18.64, AMD EPYC 9V74, Rust and Cargo 1.100.0.
- Three isolated source trees: v1.2.0 (`323b093`), previous PR #18 (`f286641`) and that same revision with the one-line profile change.
- `cargo build --release --offline --locked --jobs 4 --target-dir <fresh-directory>` bound to CPUs 0–3. Each invocation used a new target directory. There was one discarded warm-up round, then three measured rounds with varied orders. The raw nanoseconds, binary sizes and ordering are in `clean-build.json`.
- The local dependency cache was missing dev-only transitive versions. All three isolated lockfiles were adjusted identically via `cargo update --offline` (memchr 2.8.4 → 2.8.3, serde/serde_core/serde_derive 1.0.230 → 1.0.229, serde_json 1.0.157 → 1.0.154). Normal release dependencies were unchanged; the repository lockfile was not modified. This is not an exact reproduction of the original locked CI runs.
- Other local tasks were active concurrently; CPU affinity reduces contention but does not isolate shared memory/cache/IO. These small samples are exploratory, not cross-platform evidence or a replacement for fresh independent Actions results.

The candidate was also compared with both earlier compilers using `benchmarks/scale.py --only projects`, bound to CPUs 4–6. Raw reports: [versus v1.2.0](projects-baseline.json) and [versus original PR #18](projects-profile.json).

## Clean release compiler build

| Revision | Median clean build | Binary size |
| --- | ---: | ---: |
| v1.2.0 | 7.148 s | 1,633,184 bytes |
| Previous PR #18 | 7.624 s | 1,798,752 bytes |
| 16 codegen units (profile only) | 7.342 s | 1,825,032 bytes |

Relative to the previous PR the candidate reduced build time by 3.7%, at a 1.5% binary size cost. It remained 2.7% slower and 11.7% larger than v1.2.0 in this local sample. The build-time reduction mitigates the original regression; it does not establish that all platforms are now at parity.

## Project checks

Median time changes (negative is better):

| Workload | vs v1.2.0 | vs previous PR #18 |
| --- | ---: | ---: |
| 10,000 functions, fresh | -12.6% | -3.5% |
| 10,000 functions, unchanged | +0.8% | -14.5% |
| 10,000 functions, one edit | +2.4% | -6.0% |
| 50,000 functions, fresh | -18.8% | +6.4% |
| 50,000 functions, unchanged | -2.3% | +1.7% |
| 50,000 functions, one edit | -8.3% | -0.2% |

The profile-only candidate passed all ten Vértice tests. It emitted byte-identical native and WebAssembly Fibonacci programs against the previous PR compiler, and the former printed `1346269`.

The [integrated comparison](../final-check/README.md) uses GitHub Actions to test the combined changes against v1.2.0 on Linux, Windows and macOS.

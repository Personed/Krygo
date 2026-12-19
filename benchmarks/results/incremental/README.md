# Incremental checks and compiler size since Krygo 0.9.0

[PR #9](https://github.com/Personed/Krygo/pull/9) · [Compiler 031c2bc](https://github.com/Personed/Krygo/commit/031c2bccb292ad5278d9e50816957a9569dfc6cd) · [GitHub Actions run 67](https://github.com/Personed/Krygo/actions/runs/50542651730) · [Cross-language report](ci-suite/summary.md)

After editing one function in the first transitive dependency, checking took **56.8% less time on Linux, 46.1% less on Windows and 36.8% less on macOS** than 0.9.0. The release CLI shrank by **28.9% to 42.2%**. The trade-offs are a larger check cache, a small increase in unchanged check time on Linux and longer clean builds of the compiler on the local host.

## Edits inside function bodies

The fixture has 24 local packages, 49 modules and 2,329 declarations. Each cell shows the 0.9.0 and candidate medians in milliseconds, followed by the change in time. Smaller values are better.

| Runner | First leaf | Last leaf | Two leaves | Unsaved buffer |
| --- | ---: | ---: | ---: | ---: |
| [Linux x86-64](linux/tools/summary.md) | 17.704 → 7.644 (-56.8%) | 18.072 → 7.584 (-58.0%) | 17.839 → 7.798 (-56.3%) | 18.038 → 7.520 (-58.3%) |
| [Windows x86-64](windows/tools/summary.md) | 41.695 → 22.461 (-46.1%) | 45.951 → 22.369 (-51.3%) | 41.236 → 22.176 (-46.2%) | 40.788 → 22.044 (-46.0%) |
| [macOS ARM64](macos/tools/summary.md) | 14.819 → 9.370 (-36.8%) | 17.030 → 10.033 (-41.1%) | 16.004 → 10.231 (-36.1%) | 16.684 → 10.659 (-36.1%) |
| [Local Linux](local/tools/summary.md) | 14.690 → 5.897 (-59.9%) | 11.564 → 5.350 (-53.7%) | 15.619 → 6.251 (-60.0%) | 15.723 → 5.892 (-62.5%) |

The first and last leaves are transitive imports in traversal order. The two-leaf case edits both in the same invocation. The last column sends an unsaved root buffer through `--stdin`. Both compilers see the same source bytes and use separate, primed caches. Each series alternates between two valid inputs. The runner also inserts an invalid return value into an imported module, checks for an error and restores the original file before timing.

The candidate checks one edited module and reuses the other 48, or checks two and reuses 47. It reads every import, parses changed sources, reconstructs the declarations of unchanged modules and rebuilds name and type tables. It can skip bodies because functions declare their signatures and effects. Failed edits leave the last successful cache intact.

The [diagnostic comparison](diagnostics.py) ran 600 deterministic edits on a separate four-module project with Unicode, CRLF and nested blocks. Local Linux produced matching exit codes and parsed JSON for 164 successful inputs and 436 errors against the uncached 0.9.0 checker.

## Compiler and cache sizes

All sizes are bytes. The CLI columns measure the uncompressed release executable. Cache columns sum the lengths of the cold check records for this project, excluding filesystem overhead.

| Runner | 0.9.0 CLI | Candidate CLI | Change | 0.9.0 cache | Candidate cache |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Linux x86-64](linux/tools/summary.md) | 1,642,392 | 1,168,304 | -28.9% | 4,052 | 9,083 |
| [Windows x86-64](windows/tools/summary.md) | 1,748,992 | 1,011,712 | -42.2% | 4,052 | 9,083 |
| [macOS ARM64](macos/tools/summary.md) | 1,459,968 | 1,016,928 | -30.3% | 4,052 | 9,083 |
| [Local Linux](local/tools/summary.md) | 1,642,400 | 1,168,296 | -28.9% | 4,052 | 9,083 |

The release build uses Cargo's `opt-level = "s"`, full LTO, a single codegen unit and `panic = "abort"`. Unexpected internal Rust panics terminate this CLI without stack unwinding. Regular compiler errors still produce diagnostics. Krygo programs retain their own build settings.

The cache stores both source and declaration digests, logical module names and compact parser offsets for function and test bodies. The added metadata grows with the number of declarations. It contains no source text.

Median clean compiler build time was **8.27 s → 14.02 s (+69.6%)**. The [local rebuild samples](local/rebuild.json) cover four fresh target directories per version on four logical CPUs after a discarded warm-up. The versions alternate order and use the same installed Rust toolchain and offline dependency cache. This measures building the compiler from source, separately from using Krygo to build an application.

## Full checks and cache behavior

| Runner | Full check | Cold cache | Unchanged | Interface edit |
| --- | ---: | ---: | ---: | ---: |
| [Linux x86-64](linux/tools/summary.md) | 17.180 → 12.190 (-29.0%) | 17.481 → 12.414 (-29.0%) | 1.541 → 1.645 (+6.8%) | 17.694 → 12.839 (-27.4%) |
| [Windows x86-64](windows/tools/summary.md) | 38.972 → 27.989 (-28.2%) | 42.487 → 32.058 (-24.5%) | 14.082 → 11.841 (-15.9%) | 41.369 → 31.843 (-23.0%) |
| [macOS ARM64](macos/tools/summary.md) | 22.481 → 18.421 (-18.1%) | 15.238 → 13.926 (-8.6%) | 8.143 → 7.809 (-4.1%) | 17.022 → 15.305 (-10.1%) |
| [Local Linux](local/tools/summary.md) | 14.465 → 10.733 (-25.8%) | 16.378 → 11.915 (-27.3%) | 1.299 → 1.348 (+3.8%) | 15.495 → 11.302 (-27.1%) |

Full check runs without a cache. Cold cache starts with an empty directory. Unchanged includes project resolution and source hashing. The interface case renames an unused public function and forces a full check in both versions. Changes outside function or test bodies, including comments, visibility, types, imports and effects, invalidate partial reuse.

Unchanged checks took 0.104 ms longer on Linux CI and 0.049 ms longer on local Linux. They took 2.241 ms less on Windows and 0.334 ms less on macOS. Full checks and interface edits were faster on all three CI systems. Interface edits still trigger full checks. These measurements combine the changes to token handling, path resolution and the compiler build profile.

## Other project commands

| Runner | Package info | Symbols | Tree |
| --- | ---: | ---: | ---: |
| [Linux x86-64](linux/tools/summary.md) | 1.154 → 1.105 (-4.3%) | 11.709 → 10.652 (-9.0%) | 1.003 → 0.973 (-3.0%) |
| [Windows x86-64](windows/tools/summary.md) | 11.613 → 10.053 (-13.4%) | 33.812 → 26.967 (-20.2%) | 9.025 → 8.216 (-9.0%) |
| [macOS ARM64](macos/tools/summary.md) | 6.150 → 4.742 (-22.9%) | 20.173 → 16.745 (-17.0%) | 6.064 → 5.837 (-3.7%) |
| [Local Linux](local/tools/summary.md) | 2.100 → 2.106 (+0.3%) | 10.356 → 9.922 (-4.2%) | 1.108 → 1.069 (-3.5%) |

All timings include process launch and output capture. Network access and rendering in an editor are outside the measurement. Results apply to this fixture, compiler, toolchain and hardware. Small differences between short processes can reflect scheduling and startup costs.

## Generated programs

Geometric means of candidate-to-baseline ratios across ten C11 workloads and four native workloads. Each workload uses its median build and process times. Each build produces a fresh executable. File sizes refer to programs compiled by Krygo.

| Runner | Target | Build time | File size | Process time |
| --- | --- | ---: | ---: | ---: |
| Linux x86-64 | [C11](linux/summary.md) | +0.2% | 0.0% | -0.1% |
| Linux x86-64 | [Native](linux/native/summary.md) | -1.4% | 0.0% | 0.0% |
| Windows x86-64 | [C11](windows/summary.md) | -0.1% | 0.0% | -0.1% |
| Windows x86-64 | [Native](windows/native/summary.md) | -0.4% | 0.0% | -0.6% |
| macOS ARM64 | [C11](macos/summary.md) | +3.5% | 0.0% | -0.8% |
| macOS ARM64 | [Native](macos/native/summary.md) | -17.4% | 0.0% | -1.5% |
| Local Linux | [C11](local/summary.md) | -0.2% | 0.0% | -0.2% |
| Local Linux | [Native](local/native/summary.md) | -17.0% | 0.0% | +0.3% |

All generated programs kept their previous file sizes and produced the expected output. On Linux, the paired C11 checks also matched allocation counts, requested bytes, peak heap sizes, collection cycles and block reuse. The macOS C11 builds took 3.5% longer in this run. Across both targets, the largest recorded change in the CI geometric mean for process time was a 1.5% decrease on macOS.

The Linux [cross-language run](ci-suite/summary.md) includes Kotlin/JVM, Rust, Python, Go, C++ and Krygo in 34 configurations. The [raw samples](ci-suite/samples.json) contain three builds per compiled configuration and nine processes per configuration. This suite checks the same answers across languages. The version comparisons above use separate paired runs.

## Provenance and reproduction

The baseline is [v0.9.0](https://github.com/Personed/Krygo/commit/e98e50091b29d4b8cd92c88cf489fde11eb7a49a). Local results use `031c2bccb292ad5278d9e50816957a9569dfc6cd`. GitHub Actions tested the PR merge commit `f927e329963c0e883a61a2e38f25339d46456ee7` with the same Git tree as that source revision. Both CLIs report version 0.9.0. The archive uses commit IDs to distinguish them.

The [paired runner](../../compare_host.py) discards one warm-up, reverses compiler order at every sample and checks program outputs. Each CI host measures 20 processes and six builds per workload per compiler. Local Linux uses 40 processes and ten builds pinned to one logical CPU. The [tooling fixture](../../compare_tools.py) checks the reuse count on each edit. Each summary has a `samples.json` file in the same directory. The artifact ZIP files were checked against GitHub's SHA-256 digests before extracting the reports. Archived text uses LF line endings.

To verify the published data from the repository root, run the following command with Python 3.12.

```sh
python3 -X utf8 benchmarks/results/incremental/verify.py
```

To repeat the comparison with the measured source, install the [benchmark prerequisites](../../README.md) and use clean worktrees.

```sh
git worktree add --detach ../krygo-090 v0.9.0
git worktree add --detach ../krygo-edits 031c2bccb292ad5278d9e50816957a9569dfc6cd
cargo fetch --locked --manifest-path ../krygo-090/Cargo.toml
cargo fetch --locked --manifest-path ../krygo-edits/Cargo.toml
python3 -X utf8 ../krygo-edits/benchmarks/compare_host.py --baseline ../krygo-090 --samples 20 --build-samples 6
python3 -X utf8 benchmarks/results/incremental/diagnostics.py ../krygo-090/target/release/krygo ../krygo-edits/target/release/krygo
```

On Windows, pass both executable paths with the `.exe` suffix. For the two additional Linux runs choose CPU IDs available on the host. The clean compiler build script writes JSON to stdout.

```sh
taskset -c 2 python3 -X utf8 ../krygo-edits/benchmarks/compare_host.py --baseline ../krygo-090 --samples 40 --build-samples 10 --out target/local
taskset -c 2-5 python3 -X utf8 benchmarks/results/incremental/rebuild.py ../krygo-090 ../krygo-edits
```

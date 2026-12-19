# Krygo 0.9.0 compared with 0.8.0

[PR #8](https://github.com/Personed/Krygo/pull/8) · [Compiler d699df0](https://github.com/Personed/Krygo/commit/d699df078a04db04ab10f07ccf97f5611608ead5) · [GitHub Actions run 61](https://github.com/Personed/Krygo/actions/runs/50539089316) · [Cross-language report](ci-suite/summary.md)

On the unchanged 24-package project, incremental checking cut median wall time by **91.5% on Linux**, **63.4% on Windows** and **55.9% on macOS**. After editing a transitive dependency, the change versus a full 0.8.0 check was +3.0%, +10.3% and +7.6%, respectively. Incremental checking is opt-in.

## What the comparison measures

The primary baseline is [4a6b4d0](https://github.com/Personed/Krygo/commit/4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73), the merge of #7 into main. It includes the preceding native optimizations and identifies itself as 0.8.0. There is no `v0.8.0` tag. The local Linux vs #6 comparison also measures the initial 0.8.0 merge [2431e67](https://github.com/Personed/Krygo/commit/2431e67637dbda441871bdc6407976b414a823af) from #6 on the local Linux VM. Gains over #6 include [the work from #7](../native-runtime/README.md).

GitHub Actions built the test merge `f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07`. Its Git tree is identical to the source commit `d699df078a04db04ab10f07ccf97f5611608ead5`. The local runs used that source commit directly. The later commit adding this report contains documentation and benchmark data only.

## Checking a project

The [generated project](../../compare_tools.py) imports 24 local packages with 49 reachable modules and 2,329 declarations. Both versions perform the full check in the first column. In the second and third columns 0.8.0 checks the whole project, while 0.9.0 uses `--incremental`. A repeat verifies input digests. A transitive edit changes one imported function and forces a full check. The runner first checks that a type error in that same file is detected.

Each cell shows baseline → candidate in milliseconds and the percentage change in elapsed time. Negative changes mean a shorter wait. CI uses 20 measured processes per command, alternating which version starts each pair. The first process for each case is discarded. The main local run uses 40 measured processes, and the comparison with #6 uses 20.

| Runner | Full check | Unchanged | After edit |
| --- | ---: | ---: | ---: |
| [Windows x86-64](windows/tools/summary.md) | 34.393 → 35.027 (+1.8%) | 35.107 → 12.855 (-63.4%) | 33.977 → 37.480 (+10.3%) |
| [macOS ARM64](macos/tools/summary.md) | 19.835 → 19.205 (-3.2%) | 19.216 → 8.465 (-55.9%) | 16.049 → 17.265 (+7.6%) |
| [Linux x86-64](linux/tools/summary.md) | 11.086 → 11.117 (+0.3%) | 11.040 → 0.937 (-91.5%) | 11.189 → 11.522 (+3.0%) |
| [Local Linux](local/tools/summary.md) | 15.329 → 15.347 (+0.1%) | 15.033 → 2.530 (-83.2%) | 15.199 → 16.309 (+7.3%) |
| [Local Linux vs #6](original/tools/summary.md) | 17.314 → 15.570 (-10.1%) | 15.651 → 2.707 (-82.7%) | 15.025 → 16.040 (+6.8%) |

## Package inspection and symbols

`info` lists the package and its dependencies. `symbols --json` reports the declarations across the project. `tree --json` reports the dependency graph. These last two commands are new, so only the 0.9.0 times are shown. All timings include process startup and output capture in milliseconds. Compiler size is the size of the release CLI in bytes.

| Runner | Package info | Symbols | Tree | Compiler size |
| --- | ---: | ---: | ---: | ---: |
| [Windows x86-64](windows/tools/summary.md) | 9.454 → 9.478 (+0.2%) | 28.094 | 7.749 | 1,618,432 → 1,748,992 (+8.1%) |
| [macOS ARM64](macos/tools/summary.md) | 7.132 → 6.784 (-4.9%) | 16.906 | 6.734 | 1,360,160 → 1,459,968 (+7.3%) |
| [Linux x86-64](linux/tools/summary.md) | 0.695 → 0.706 (+1.6%) | 8.132 | 0.657 | 1,515,200 → 1,642,392 (+8.4%) |
| [Local Linux](local/tools/summary.md) | 2.091 → 2.206 (+5.5%) | 10.832 | 1.191 | 1,515,192 → 1,642,400 (+8.4%) |
| [Local Linux vs #6](original/tools/summary.md) | 1.942 → 2.260 (+16.4%) | 10.547 | 1.971 | 1,505,304 → 1,642,400 (+9.1%) |

The compiler grew by 7.3% to 8.4% on the three CI systems. Repeated checks still read the imported modules. After a change the compiler also parses and checks the project and updates the cache on success. For small projects or frequent edits, measure this overhead before enabling incremental diagnostics.

These timings cover local packages. Registry round trips, Git server throughput, remote cache verification and VS Code rendering are outside this workload. The [loopback tests](../../../tests/git_packages.py) exercise installation, version conflicts, rollback, restoration and cache tampering separately.

## Generated programs

Each row is the geometric mean of candidate-to-baseline ratios minus one. Build and process times use each program's median. File size tracks the program executable. Each system ran ten C11 programs and four direct native programs with the same inputs and expected outputs. CI and the local comparison with #6 use six builds and 20 executions per case. Local main uses ten builds and 40 executions.

| Runner | Target | Build time | File size | Process time |
| --- | --- | ---: | ---: | ---: |
| Windows x86-64 | [C11](windows/summary.md) | +0.9% | 0.0% | 0.0% |
| Windows x86-64 | [Native](windows/native/summary.md) | +0.7% | 0.0% | 0.0% |
| macOS ARM64 | [C11](macos/summary.md) | -2.2% | 0.0% | -1.3% |
| macOS ARM64 | [Native](macos/native/summary.md) | -3.7% | 0.0% | -3.2% |
| Linux x86-64 | [C11](linux/summary.md) | -0.1% | 0.0% | -0.2% |
| Linux x86-64 | [Native](linux/native/summary.md) | -1.3% | 0.0% | +0.6% |
| Local Linux | [C11](local/summary.md) | +0.1% | 0.0% | -1.1% |
| Local Linux | [Native](local/native/summary.md) | -19.2% | 0.0% | -2.3% |
| Local Linux vs #6 | [C11](original/summary.md) | -1.0% | 0.0% | -0.8% |
| Local Linux vs #6 | [Native](original/native/summary.md) | -27.9% | -22.4% | -31.7% |

Against main, the generated executables had the same size in all 42 CI comparisons. The Linux C11 allocation counts, cumulative requested bytes and heap peaks matched. The largest rise in median process time was +7.9% for macOS C11 `race`. The largest fall was -17.3% for macOS C11 `inspect`. This change leaves the code generators untouched. A single timed run on shared CI hardware cannot establish an execution speedup. The separate local comparison with #6 measured a 31.7% drop in native process time and includes the native optimizer from #7.

## Other languages

The [Linux suite](ci-suite/summary.md) has 34 configurations across race scoring, Fibonacci, prime counting and UTF-8 lap records. It includes Krygo's supported targets, Kotlin/JVM, Rust, Python, Go and C++. The [raw data](ci-suite/samples.json) includes toolchain versions, three fresh builds for compiled programs, nine process measurements after warm-up and peak RSS. The process times include startup for every implementation, including the JVM. Compare results within a workload on the same runner.

## Reproduce and verify

The [runner guide](../../README.md) lists dependencies and input checks. Run these commands from the checkout containing this report. The verification step recomputes the fixture digest, checks the revision and sample counts, regenerates all 16 summaries and checks the three tables above.

```sh
python3 -X utf8 benchmarks/results/v0.9/verify.py
git worktree add --detach ../krygo-base 4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73
git worktree add --detach ../krygo-initial 2431e67637dbda441871bdc6407976b414a823af
git worktree add --detach ../krygo-candidate d699df078a04db04ab10f07ccf97f5611608ead5
cd ../krygo-candidate
cargo fetch --locked
cargo fetch --locked --manifest-path ../krygo-base/Cargo.toml
cargo fetch --locked --manifest-path ../krygo-initial/Cargo.toml
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-base
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-initial --out target/initial
```

On the local Linux VM we used `taskset -c 2` for both rounds and added `--samples 40 --build-samples 10` for the primary comparison. CI used default counts on each platform. Run `cargo build --release --locked` and `python3 benchmarks/run.py` with the [Linux prerequisites](../../README.md) for the language comparison. Timings vary with hardware, toolchain, scheduling and runner load.

The tables link to the individual comparison reports. Each report has a sibling `samples.json` with the observations. The CI ZIPs were verified against GitHub's SHA-256 digests before extracting the reports. The archived text uses LF line endings.

## Compiler reproducibility check

On the local x86-64 Linux VM, two separate extractions of `Cargo.toml`, `Cargo.lock`, `build.rs`, `src` and `support` from `d699df0` each ran `cargo build --locked --offline --release` with rustc 1.100.1. Both executables matched the measured compiler byte for byte. SHA-256 was `5d74b497dbd9e5c45311c7d4eabe2daef726e6b17665eaee8d64c559fc01de5a`. This check covers one host and toolchain. Each platform also tested compiler ZIP generation with reordered inputs and modified timestamps.

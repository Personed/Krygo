# Krygo 1.0.1 performance changes relative to 1.0.0

[PR #12](https://github.com/Personed/Krygo/pull/12) compared [cd29751](https://github.com/Personed/Krygo/commit/cd2975133977d1ee7e060297b85d30a884e5fc53) with [v1.0.0](https://github.com/Personed/Krygo/releases/tag/v1.0.0). The [paired run](https://github.com/Personed/Krygo/actions/runs/50650661946) measured the GitHub test merge `11e11e8` before the version bump. The [merge on main](https://github.com/Personed/Krygo/commit/c9a4cf7d192c054c2c147fc373364d132353c429) has the same source tree. The release workflow builds the final packages separately.

## Compiler and generated programs

Negative values mean smaller files or less time. Cargo measures four clean builds of the compiler itself per version. The check column measures `krygo check` without an incremental cache on a 49-module project. The final two columns cover ten programs compiled with the default Rust backend.

| System | Compiler size | Cargo build | Check | Compile programs | Run programs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Linux | -2.0% | +1.3% | -30.7% | -8.8% | -9.5% |
| Windows | -2.4% | +1.8% | -13.4% | -6.9% | -1.9% |
| macOS | -1.6% | -0.9% | -18.7% | -6.5% | -4.9% |

Each comparison alternated the order of the two versions on one machine after warm-up. Each program had six builds into fresh output files and 20 executions per version. For each program we divide the candidate median by the baseline median and subtract one. The table reports the median of these changes.

Build time decreased in 28 of 30 comparisons. The exceptions were `list` on Windows (+7.5%) and `gc` on macOS (+2.9%). Process time increased for `race` on Linux (+0.05%) and Windows (+1.7%) and for `primes` on macOS (+2.3%). On a separate [Intel Xeon 6973P-C runner](linux/repeat/summary.md), Fibonacci and Map took 19.8% and 2.2% less time across 60 pairs.

## List workloads

The focused jobs ran on separate machines. Each run starts a new process and checks the result. The large case changes only the argument to `record`. Startup can dominate the original case. On Windows, the short `list` case improved by just 0.024 ms, within the variation across launches. On macOS, it took 1.2% less time in the main suite but 9.0% more in the focused run.

| System | Entries | Pairs | Inspect last item | Update and sum |
| --- | ---: | ---: | ---: | ---: |
| Linux | [4,096](linux/original/summary.md) | 120 | -2.04% | -2.14% |
| Linux | [2,097,152](linux/large/summary.md) | 40 | -73.57% | -38.37% |
| Windows | [4,096](windows/original/summary.md) | 120 | -0.72% | -0.39% |
| Windows | [2,097,152](windows/large/summary.md) | 40 | -46.61% | -34.58% |
| macOS | [4,096](macos/original/summary.md) | 120 | -7.03% | +8.99% |
| macOS | [2,097,152](macos/large/summary.md) | 40 | -27.41% | -12.58% |

## Reports and reproduction

Each report has a matching `samples.json` in its directory. The Vértice benchmark checks a fixed transcript for 720 races.

| System | Default | C11 | Native | Vértice | Project commands | Clean builds |
| --- | --- | --- | --- | --- | --- | --- |
| Linux x86-64 | [Rust](linux/rust/summary.md) | [C11](linux/host/summary.md) | [Native](linux/native/summary.md) | [Vértice](linux/vertice/summary.md) | [Tools](linux/tools/summary.md) | [JSON](linux/rebuild.json) |
| Windows x86-64 | [Rust](windows/rust/summary.md) | [C11](windows/host/summary.md) | [Native](windows/native/summary.md) | [Vértice](windows/vertice/summary.md) | [Tools](windows/tools/summary.md) | [JSON](windows/rebuild.json) |
| macOS ARM64 | [Rust](macos/rust/summary.md) | [C11](macos/host/summary.md) | [Native](macos/native/summary.md) | [Vértice](macos/vertice/summary.md) | [Tools](macos/tools/summary.md) | [JSON](macos/rebuild.json) |

Run `python3 -X utf8 benchmarks/results/v1.0.1/verify.py` at the repository root to recalculate the tables. To collect new measurements, follow the [paired benchmark instructions](../../README.md#check-list-processing-and-compiler-builds).

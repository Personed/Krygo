# Krygo 1.0.0 compared with 0.9.2

[PR #11](https://github.com/Personed/Krygo/pull/11) · [Baseline v0.9.2](https://github.com/Personed/Krygo/commit/4ad6f62369aa880a8036e6e896b21d0dbb7dc58c) · Candidate [0e29e22](https://github.com/Personed/Krygo/commit/0e29e221434333f9d467e1a2147d6edca8bdf31a) · [GitHub Actions run](https://github.com/Personed/Krygo/actions/runs/50600078014)

For ten programs using the default Rust backend, the median reduction in build time was **15.8% on Linux, 14.2% on Windows and 14.5% on macOS**. The median reduction in process time was 21.1% on Linux, 10.1% on Windows and 17.4% on macOS. On the Linux Intel Xeon 6973P-C runner, Fibonacci took 57.1% less time and the map workload took 35.5% less than with 0.9.2. Both also finished faster than with 0.9.1 on that runner.

## Compiling and running programs

Each cell shows the median of per-program changes in time. A negative value means less time. The Vértice terminal has its own row. Open any backend report for the raw times, output sizes and median absolute deviations. Each report has a sibling `samples.json`.

| System | Backend | Programs | Build time | Process time |
| --- | --- | ---: | ---: | ---: |
| Linux x86-64 | [Rust](linux/rust/summary.md) | 10 | -15.8% | -21.1% |
| Linux x86-64 | [C11](linux/host/summary.md) | 10 | +0.5% | -0.2% |
| Linux x86-64 | [Native](linux/native/summary.md) | 4 | +0.4% | +0.1% |
| Linux x86-64 | [Vértice](linux/vertice/summary.md) | 1 | -16.9% | -15.2% |
| Windows x86-64 | [Rust](windows/rust/summary.md) | 10 | -14.2% | -10.1% |
| Windows x86-64 | [C11](windows/host/summary.md) | 10 | +0.6% | -0.2% |
| Windows x86-64 | [Native](windows/native/summary.md) | 4 | 0.0% | -0.1% |
| Windows x86-64 | [Vértice](windows/vertice/summary.md) | 1 | -13.5% | -10.6% |
| macOS ARM64 | [Rust](macos/rust/summary.md) | 10 | -14.5% | -17.4% |
| macOS ARM64 | [C11](macos/host/summary.md) | 10 | +1.1% | -0.5% |
| macOS ARM64 | [Native](macos/native/summary.md) | 4 | -2.3% | -0.2% |
| macOS ARM64 | [Vértice](macos/vertice/summary.md) | 1 | -3.6% | -0.7% |

### Default backend process times

The table shows 0.9.2 → 1.0.0 in milliseconds, including process startup. Build time decreased in 30 of 30 Rust comparisons. No Rust process median increased by more than 1% in this run. Scheduling and startup costs can outweigh the work in a short program. Small differences close to the measured spread may change on another run.

| Program | Linux | Windows | macOS |
| --- | ---: | ---: | ---: |
| `race` | 15.056 → 11.280 (-25.1%) | 22.786 → 20.020 (-12.1%) | 15.413 → 10.496 (-31.9%) |
| `fib` | 6.199 → 2.656 (-57.1%) | 15.064 → 10.695 (-29.0%) | 8.797 → 5.090 (-42.1%) |
| `primes` | 51.854 → 51.448 (-0.8%) | 74.827 → 74.763 (-0.1%) | 38.219 → 37.879 (-0.9%) |
| `laps` | 12.540 → 12.496 (-0.4%) | 54.871 → 53.483 (-2.5%) | 29.791 → 29.712 (-0.3%) |
| `utf8` | 19.073 → 15.825 (-17.0%) | 135.891 → 91.507 (-32.7%) | 46.855 → 37.362 (-20.3%) |
| `list` | 0.575 → 0.573 (-0.3%) | 11.220 → 11.319 (+0.9%) | 2.336 → 2.248 (-3.7%) |
| `map` | 1.975 → 1.275 (-35.5%) | 11.259 → 10.354 (-8.0%) | 3.950 → 3.376 (-14.6%) |
| `strings` | 10.557 → 7.480 (-29.1%) | 52.185 → 35.610 (-31.8%) | 40.379 → 30.961 (-23.3%) |
| `gc` | 10.144 → 7.343 (-27.6%) | 70.115 → 50.393 (-28.1%) | 36.107 → 25.849 (-28.4%) |
| `inspect` | 0.557 → 0.560 (+0.5%) | 8.010 → 7.920 (-1.1%) | 2.163 → 2.127 (-1.7%) |

The [Vértice test](../../vertice.py) checks the complete transcript of 180 seasons and 720 races on every run. Its results stay separate from the ten smaller programs. The [initial revision](https://github.com/Personed/Krygo/actions/runs/50599413565) preceded the conditional increment optimization and the change to compiler code generation units.

## Rechecking the Linux Intel regressions

The [0.9.2 release](https://github.com/Personed/Krygo/releases/tag/v0.9.2) reported slower Fibonacci and map workloads on an Intel Xeon Platinum 8370C. The table shows the exact CPUs used here. Each row is an independent paired comparison against the labeled baseline on the same runner. The left and right numbers are the baseline and candidate process medians in milliseconds.

| Linux CPU | Baseline | Runs per version | Fibonacci (ms) | Map (ms) |
| --- | --- | ---: | ---: | ---: |
| Intel(R) Xeon(R) 6973P-C | [0.9.2](linux/rust/summary.md) | 20 | 6.199 → 2.656 (-57.1%) | 1.975 → 1.275 (-35.5%) |
| Intel(R) Xeon(R) 6973P-C | [0.9.1](linux/reference/summary.md) | 60 | 5.406 → 2.666 (-50.7%) | 1.842 → 1.227 (-33.4%) |
| AMD EPYC 9V74 80-Core Processor | [0.9.2](linux/repeat/summary.md) | 60 | 7.434 → 3.005 (-59.6%) | 1.428 → 1.106 (-22.6%) |
| AMD EPYC 9V74 80-Core Processor | [0.9.1](linux/older/summary.md) | 60 | 6.846 → 3.023 (-55.9%) | 1.399 → 1.111 (-20.6%) |

The first pair of rows uses the main Linux runner. The next pair comes from the Linux test job. The two 0.9.1 comparisons use the exact commit [792a9e7](https://github.com/Personed/Krygo/commit/792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40). Each extra comparison uses 60 fresh processes per compiler. No workload or expected answer changed. On the Intel Xeon 6973P-C, the candidate finished first in all 20 pairs per case against 0.9.2 and all 60 pairs per case against 0.9.1. This is evidence from a different Xeon model than the original 8370C.

- [Fibonacci](../../fib/main.kg) still computes the recursive tree without memoization. The Rust emitter can inline three levels of a small pure scalar function with two self calls. It limits the number of IR nodes and leaves larger functions alone.
- [Map](../../host/map.kg) still assigns 16,384 awards to 1,024 drivers, preserves a snapshot and removes 256 entries. Identical key bindings or literals can use one ordered entry lookup. A fallback and the right operand still run before insertion, including when the key exists.
- Conditional increments select an operand and the corresponding overflow location. The program only evaluates nested conditions on the original branch. A literal string list passed to `text::join` can borrow its parts.

## Compiler and project tools

The first table measures building applications. A [separate local measurement](rebuild.json) timed clean release builds of the compiler itself on Linux x86-64 with 9 available CPUs and Rust 1.100.0. With eight code generation units and full LTO, the median changed from 10.38 s to 8.21 s (-20.8%). Each version had one warm-up and four clean builds in alternating order using offline dependencies. This is a single-machine result.

The platform links show the eleven package and editor commands on a 49-module project. The table measures the size of each compiler executable, in bytes, before packaging.

| Runner | 0.9.2 | 1.0.0 | Change |
| --- | ---: | ---: | ---: |
| [Linux](linux/tools/summary.md) | 1,174,264 | 1,192,120 | +1.5% |
| [Windows](windows/tools/summary.md) | 1,017,344 | 1,039,360 | +2.2% |
| [macOS](macos/tools/summary.md) | 1,016,928 | 1,033,520 | +1.6% |

## Reproduction

The PR merge tested by CI was `e92498d6ebc7aeb23baa5021c1ada2b91317412f`. Its tree equals the candidate tree. The benchmark summaries and this archive were added after timing. Both compilers were built from source on each machine. Both ran the same programs on identical inputs. The runner discarded warm-ups and alternated order. Each fresh application build included compiler startup, external tools and linking, with incremental caching off.

The main series has six builds and twenty process timings per compiler per case. Across the three platforms that gives 900 application builds, 3,000 program executions and 1,320 separate command timings. The focused Linux comparisons add 72 builds and 720 executions. Only the separate Linux C11 diagnostics collect allocator counters. Timing differences alone do not fail CI.

[Install the prerequisites](../../README.md#compare-two-c11-builds) and follow the paired runner instructions with v0.9.2 as the baseline. Use the same command with `--rust-cases fib map --samples 60` in place of `--with-rust --with-vertice` for a focused rerun. Check the saved results from the root of this repository with

```sh
python3 -X utf8 benchmarks/results/v1.0/verify.py
```

The verifier recomputes the tables and checks the revision, expected answers, sample counts, input hashes, memory counters and per-run reports. The [replay check](../builds-and-runtime/replay.py) compared 8,192 events in both directions and rejected five malformed recordings on each system.

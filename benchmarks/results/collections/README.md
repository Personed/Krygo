# C11 collection updates

[Baseline 4ce6140](https://github.com/Personed/Krygo/commit/4ce61402621b2ede693afd14e3d234fe58dee455) · [Candidate eb2f530](https://github.com/Personed/Krygo/commit/eb2f53053440581942380857ee49a23a70f20c9f) · [Paired CI run](https://github.com/Personed/Krygo/actions/runs/50526494529) · [Method](../../README.md#compare-two-c11-builds)

The baseline already includes the C11 improvements from [PR #3](https://github.com/Personed/Krygo/pull/3). Both compilers report version 0.7.1. The change in [PR #4](https://github.com/Personed/Krygo/pull/4) targets repeated updates to the same collection binding. Across four hosts, the [lap list](../../host/list.kg) ran **6.71–31.84× faster** and the [score table](../../host/map.kg) ran **4.72–19.69× faster**. These speedups apply to the two programs measured here.

## What changed

The old C11 code allocated and copied a full container for each update. The new code can keep writing to an exclusive buffer. Copying a value, passing it to a function or iterating over it protects the original contents. The next write to shared storage makes a private copy. A growing list can then append several more elements without allocating. The [backend guide](../../../docs/backends.md#memory-and-evaluation) describes the checks and growth policy.

- **List** records 4,096 laps, preserves the session, updates every time with a penalty and sums the original and adjusted values. The expected output is `737130486`.
- **Map** applies 16,384 awards to 1,024 drivers, preserves the standings and removes 256 drivers. The combined checksum is `81995244`. Most writes replace an existing score. Sorted insertions and removals can still move many elements.

## Paired times

Each arrow shows the median for the baseline followed by the candidate on the same machine. Execution includes process startup. Build time includes compiler startup, C compilation and linking. Speedups use unrounded medians. The linked reports also include the median absolute deviation of each runtime.

| Host | Case | Run ms | Speedup | Build ms (change) | Executable bytes |
| --- | --- | ---: | ---: | ---: | ---: |
| [Linux CI](linux/summary.md) | list | 15.987 → 0.903 | 17.69× | 130.47 → 125.94 (-3.5%) | 18,568 → 18,568 |
| [Linux CI](linux/summary.md) | map | 18.878 → 2.098 | 9.00× | 165.26 → 176.03 (+6.5%) | 18,568 → 18,568 |
| [Windows CI](windows/summary.md) | list | 241.255 → 7.578 | 31.84× | 201.32 → 195.13 (-3.1%) | 45,056 → 44,544 |
| [Windows CI](windows/summary.md) | map | 211.991 → 10.769 | 19.69× | 228.11 → 237.51 (+4.1%) | 46,592 → 47,104 |
| [macOS CI](macos/summary.md) | list | 19.679 → 2.935 | 6.71× | 149.32 → 138.02 (-7.6%) | 50,488 → 50,488 |
| [macOS CI](macos/summary.md) | map | 22.045 → 4.670 | 4.72× | 178.38 → 209.91 (+17.7%) | 50,584 → 50,616 |
| [Linux VM](local/summary.md) | list | 16.896 → 0.990 | 17.06× | 115.92 → 114.69 (-1.1%) | 18,640 → 14,536 |
| [Linux VM](local/summary.md) | map | 19.420 → 2.124 | 9.14× | 149.87 → 158.50 (+5.8%) | 18,648 → 18,656 |

The score table took **4.1–17.7% longer to compile**, with the largest increase on macOS. The lap list built 1.1–7.6% faster. The largest increase in executable size was 512 bytes for the Windows score table.

The five control programs measure scalar loops, recursion, prime counting, lap parsing and Unicode labels. Their median run times changed by at most 4.1% in either direction across the four hosts. The largest increase was the macOS Unicode case, from 44.306 to 46.111 ms. Scheduling and compiler versions can affect the results, particularly for short-lived processes.

## Memory and snapshots

The two Linux hosts reported identical counts in separate instrumented builds. Calls include `malloc`, `calloc` and `realloc` from generated code. Cumulative bytes include every allocation request. Peak bytes measure simultaneous managed storage, including unused capacity. Both versions ended with zero live managed bytes.

| Case | Allocator calls | Cumulative bytes | Peak managed bytes | Collections |
| --- | ---: | ---: | ---: | ---: |
| list | 12,289 → 45 | 403,341,360 → 703,344 | 328,112 → 218,544 | 2,392 → 7 |
| map | 16,642 → 40 | 528,261,216 → 332,384 | 229,040 → 116,976 | 5,344 → 4 |

Extra capacity has a cost. A separate [correctness test](../../../tests/host.py) compared 12,000 edits, saves and restores with an independent Python model. On the local Linux host, peak managed memory increased from **224,325 to 227,908 bytes (+1.6%)** while collections fell from 921 to 760. The test checks every row of output. This diagnostic is separate from the two timed workloads.

## Reproduce the comparison

Use the [prerequisites](../../README.md#compare-two-c11-builds) for the paired runner. From a clean checkout of the candidate, run the following commands.

```sh
git worktree add --detach ../krygo-base 4ce61402621b2ede693afd14e3d234fe58dee455
python3 -m unittest discover -s benchmarks
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-base
```

Each CI host used six timed builds and 20 fresh executions per version and workload. The Linux development VM ran with `taskset -c 2` and `--build-samples 12 --samples 60`. The seven workloads on four hosts account for **420 timed builds and 1,680 timed executions**, with additional warm-ups and correctness checks. Each pair alternates which compiler goes first. Every execution had to print its expected result.

## Reports and raw samples

| Run | Summary | Raw data |
| --- | --- | --- |
| Linux x86-64, local | [Report](local/summary.md) | [Samples](local/samples.json) |
| Linux x86-64, CI | [Report](linux/summary.md) | [Samples](linux/samples.json) |
| Windows x86-64, CI | [Report](windows/summary.md) | [Samples](windows/samples.json) |
| macOS ARM64, CI | [Report](macos/summary.md) | [Samples](macos/samples.json) |
| Cross-language suite, [baseline CI](https://github.com/Personed/Krygo/actions/runs/50510960446) | [Report](baseline/summary.md) | [Samples](baseline/samples.json) |
| Cross-language suite, candidate CI | [Report](ci-suite/summary.md) | [Samples](ci-suite/samples.json) |

The last two reports each cover 34 configurations of four workloads with Krygo, Rust, Kotlin/JVM, Python, Go and C++. They came from separate runners. Use the paired measurements above to evaluate the collection changes.

The CI files identify the temporary merge `0e0ede3`, which has the same source tree as `eb2f530`. The local reports retain the checkout identifiers from the development VM. Local `bd28bfa` and `e502c20` match the Git trees of `4ce6140` (`0841934`) and `eb2f530` (`c139d27`), respectively. Windows line endings are normalized to LF in the repository.

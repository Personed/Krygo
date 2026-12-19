# Krygo 0.8.0 performance

[PR #6](https://github.com/Personed/Krygo/pull/6) · Base [8242478](https://github.com/Personed/Krygo/commit/8242478fa9b6394a9df9ea594d12e352fb3185bf) · Candidate [5ce2875](https://github.com/Personed/Krygo/commit/5ce28754c46872fb0756ea7a8a2ccc333abcda3e) · [CI run](https://github.com/Personed/Krygo/actions/runs/50532604400) · [Method](../../README.md#compare-two-c11-builds)

The base includes [#5](https://github.com/Personed/Krygo/pull/5) and [#4](https://github.com/Personed/Krygo/pull/4). The measurements isolate the subsequent changes in 0.8.0. Each pair uses the same runner, source, inputs and expected output. The native comparison measures the default local code generator for `--target native`. The C11 comparison holds the compiler backend fixed.

## Results at a glance

- Direct scalar compilation cut build time **94.1% on Windows** and **94.4% on macOS**. The same programs took **24.7% and 49.3% longer to run** on these systems. Windows executable size fell from roughly 39 KB to 2,560 bytes.
- On Linux CI, both versions used direct ELF. Six million calls to a short scoring helper took **16.732 → 7.957 ms**. The other three process medians changed by less than 3% each.
- Across the four hosts, reading a growing list through a function ran **2.17–9.88× faster**. Ordered map updates ran **1.06–1.40× faster**. The largest C11 execution regression was the macOS telemetry test at **+13.4%**.

## Native compilation and execution

The four programs use `--target native`. On Windows and macOS the base invoked a C compiler at `-O2` and the candidate generated the executable directly. On Linux both revisions emitted ELF. Each column gives the geometric mean of the four ratios of candidate to baseline medians. Negative changes are reductions.

| Runner | Build time | File size | Process time |
| --- | ---: | ---: | ---: |
| [Linux CI](linux/native/summary.md) | +0.9% | +0.6% | -17.2% |
| [Windows CI](windows/native/summary.md) | -94.1% | -93.6% | +24.7% |
| [macOS CI](macos/native/summary.md) | -94.4% | -1.2% | +49.3% |
| [Linux VM](local/native/summary.md) | +10.0% | +0.6% | -17.5% |

Compilation includes the Krygo CLI and any external tools. Process time includes startup. The new machine encoders use checked arithmetic and a small register allocator. GCC and Clang have more extensive optimizers. Use `--target host` to keep the C11 path and measure your workload.

### Native medians by program

| Runner | Case | Build ms | Bytes | Process ms | Speedup |
| --- | --- | ---: | ---: | ---: | ---: |
| Linux CI | race | 1.06 → 1.08 | 939 → 930 | 15.909 → 15.562 | 1.02× |
| Linux CI | fib | 1.04 → 1.03 | 653 → 653 | 10.077 → 10.078 | 1.00× |
| Linux CI | primes | 1.05 → 1.07 | 980 → 970 | 70.230 → 71.053 | 0.99× |
| Linux CI | calls | 1.07 → 1.08 | 739 → 772 | 16.732 → 7.957 | 2.10× |
| Windows CI | race | 116.86 → 6.76 | 39,936 → 2,560 | 17.694 → 21.282 | 0.83× |
| Windows CI | fib | 116.06 → 7.14 | 39,936 → 2,560 | 11.966 → 15.173 | 0.79× |
| Windows CI | primes | 121.55 → 6.98 | 39,936 → 2,560 | 65.463 → 77.052 | 0.85× |
| Windows CI | calls | 116.91 → 7.04 | 39,424 → 2,560 | 9.695 → 13.077 | 0.74× |
| macOS CI | race | 124.23 → 9.09 | 33,704 → 33,298 | 20.845 → 29.058 | 0.72× |
| macOS CI | fib | 195.15 → 11.44 | 33,704 → 33,298 | 18.641 → 28.845 | 0.65× |
| macOS CI | primes | 114.41 → 5.89 | 33,704 → 33,298 | 54.380 → 88.292 | 0.62× |
| macOS CI | calls | 124.47 → 5.67 | 33,704 → 33,298 | 10.919 → 15.506 | 0.70× |
| Linux VM | race | 1.29 → 1.19 | 939 → 930 | 16.407 → 16.143 | 1.02× |
| Linux VM | fib | 1.25 → 1.77 | 653 → 653 | 10.584 → 10.578 | 1.00× |
| Linux VM | primes | 1.08 → 1.18 | 980 → 970 | 74.524 → 74.523 | 1.00× |
| Linux VM | calls | 1.25 → 1.29 | 739 → 772 | 17.288 → 8.156 | 2.12× |

A speedup of 1× means the medians were equal. A number below 1× means the new executable took longer. The [calls program](../../calls/main.kg) applies a small scoring helper six million times. The direct optimizer can inline the helper while retaining overflow checks. The [recursive Fibonacci program](../../fib/main.kg) still needs two recursive results per step and cannot use the tail-call optimization.

### Two rounds of native generation

The [first run](https://github.com/Personed/Krygo/actions/runs/50531995700) measured [8f3c431](https://github.com/Personed/Krygo/commit/8f3c4314c97f32e6ed1645e3f4edf5a2173d28ff) against the same base. We then let leaf functions use volatile registers, emitted ARM64 arithmetic directly on register operands and shortened conditional branches to traps. These runs can use different machines. Compare each candidate with its own paired baseline. A difference between runs cannot by itself establish the effect of one optimization.

| Runner | Initial process change | Final process change | Initial primes ms | Final primes ms |
| --- | ---: | ---: | ---: | ---: |
| Linux CI | -11.7% | -17.2% | 63.755 → 63.685 | 70.230 → 71.053 |
| Windows CI | +22.6% | +24.7% | 56.797 → 67.708 | 65.463 → 77.052 |
| macOS CI | +88.4% | +49.3% | 40.251 → 108.313 | 54.380 → 88.292 |
| Linux VM | -17.4% | -17.5% | 73.233 → 73.512 | 74.524 → 74.523 |

## Collections and C11 calls

Both versions used `--target host` on ten workloads. [inspect](../../host/inspect.kg) calls a read-only helper after each of 4,096 list insertions. The helper now reads the list without forcing a copy on the next append. [map](../../host/map.kg) applies 16,384 awards across 1,024 drivers, keeps a snapshot and removes 256 keys. The compiler reuses the sorted position for a read and update with identical stable keys.

| Runner | Build time, all ten | Inspect ms | Speedup | Map ms | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Linux CI](linux/summary.md) | -1.3% | 6.924 → 0.743 | 9.32× | 1.921 → 1.407 | 1.36× |
| [Windows CI](windows/summary.md) | -0.5% | 68.114 → 6.897 | 9.88× | 7.426 → 7.000 | 1.06× |
| [macOS CI](macos/summary.md) | -0.4% | 10.933 → 5.044 | 2.17× | 4.464 → 4.119 | 1.08× |
| [Linux VM](local/summary.md) | -0.7% | 7.749 → 0.816 | 9.50× | 1.933 → 1.382 | 1.40× |

By program, the largest increases among the ten C11 workloads were as follows. Medians close to one another can reflect noise. The linked reports include median absolute deviation.

| Runner | Largest build change | Largest process change |
| --- | ---: | ---: |
| Linux CI | fib +0.1% | gc +5.1% |
| Windows CI | gc +1.7% | fib +1.1% |
| macOS CI | laps +12.1% | gc +13.4% |
| Linux VM | race +2.7% | gc +4.5% |

### Separate Linux allocation runs

These counters come from an instrumented build of `inspect`, outside the timed runs. Requested bytes accumulate across the whole process. Peak managed bytes measure the maximum size of the active managed heap. Process RSS includes additional memory.

| Runner | Allocator calls | Requested bytes | Peak managed bytes | Collections |
| --- | ---: | ---: | ---: | ---: |
| Linux CI | 4,097 → 44 | 134,643,760 → 637,760 | 261,984 → 218,544 | 1,028 → 6 |
| Linux VM | 4,097 → 44 | 134,643,760 → 637,760 | 261,984 → 218,544 | 1,028 → 6 |

All Linux C11 diagnostics finished with zero live and zero cached bytes. Windows and macOS have no allocator counters in this suite.

## Reports and samples

CI uses six fresh builds and 20 process launches per compiler, workload and platform. The additional Linux VM uses one CPU (`taskset -c 2`), 12 builds and 60 launches. The runner alternates order and discards one warm-up per phase. Each round contains **840 timed builds and 3,360 timed executions** across the paired comparisons.

### Final run

| Runner | Native | C11 |
| --- | --- | --- |
| Linux CI | [Report](linux/native/summary.md) · [JSON](linux/native/samples.json) | [Report](linux/summary.md) · [JSON](linux/samples.json) |
| Windows CI | [Report](windows/native/summary.md) · [JSON](windows/native/samples.json) | [Report](windows/summary.md) · [JSON](windows/samples.json) |
| macOS CI | [Report](macos/native/summary.md) · [JSON](macos/native/samples.json) | [Report](macos/summary.md) · [JSON](macos/samples.json) |
| Linux VM | [Report](local/native/summary.md) · [JSON](local/native/samples.json) | [Report](local/summary.md) · [JSON](local/samples.json) |

### Initial run

| Runner | Native | C11 |
| --- | --- | --- |
| Linux CI | [Report](pre-tuning/linux/native/summary.md) · [JSON](pre-tuning/linux/native/samples.json) | [Report](pre-tuning/linux/summary.md) · [JSON](pre-tuning/linux/samples.json) |
| Windows CI | [Report](pre-tuning/windows/native/summary.md) · [JSON](pre-tuning/windows/native/samples.json) | [Report](pre-tuning/windows/summary.md) · [JSON](pre-tuning/windows/samples.json) |
| macOS CI | [Report](pre-tuning/macos/native/summary.md) · [JSON](pre-tuning/macos/native/samples.json) | [Report](pre-tuning/macos/summary.md) · [JSON](pre-tuning/macos/samples.json) |
| Linux VM | [Report](pre-tuning/local/native/summary.md) · [JSON](pre-tuning/local/native/samples.json) | [Report](pre-tuning/local/summary.md) · [JSON](pre-tuning/local/samples.json) |

### Full Linux comparison

Each suite covers 34 combinations across four workloads with Krygo, Rust, C++, Go, Kotlin/JVM and Python. These independent jobs ran on separate machines. Use the paired tables above for revision comparisons.

- [Merged base](baseline/summary.md) · [JSON](baseline/samples.json) · [CI job](https://github.com/Personed/Krygo/actions/runs/50530961095)
- [Initial candidate](pre-tuning/ci-suite/summary.md) · [JSON](pre-tuning/ci-suite/samples.json)
- [Final candidate](ci-suite/summary.md) · [JSON](ci-suite/samples.json)

## Reproduce and verify

Use a clean checkout of the measured compiler. Fetch its locked dependencies before the offline build. The paired runner writes both reports to `target/host-comparison`, with native data in the `native` subdirectory.

```sh
git worktree add --detach ../krygo-base 8242478fa9b6394a9df9ea594d12e352fb3185bf
git worktree add --detach ../krygo-08 5ce28754c46872fb0756ea7a8a2ccc333abcda3e
cd ../krygo-08
cargo fetch --locked
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-base
```

In the checkout containing these reports, run `python3 benchmarks/results/v0.8/verify.py`. The script checks revisions, case names, expected answers, input hashes, sample counts and heap diagnostics. It reconstructs each machine summary from the raw observations. Windows line endings are normalized to LF.

GitHub Actions recorded merge revisions `1003163` and `8227553`. Their files match the candidate commits. The local VM used snapshots of the same Git trees.

| Stage | GitHub commit | Local snapshot | Git tree |
| --- | --- | --- | --- |
| Merged base | [8242478](https://github.com/Personed/Krygo/commit/8242478fa9b6394a9df9ea594d12e352fb3185bf) | `42ff6c3` | `b0d907b` |
| First compiler | [8f3c431](https://github.com/Personed/Krygo/commit/8f3c4314c97f32e6ed1645e3f4edf5a2173d28ff) | `2080dcd` | `5040cbb` |
| Final compiler | [5ce2875](https://github.com/Personed/Krygo/commit/5ce28754c46872fb0756ea7a8a2ccc333abcda3e) | `d25ba62` | `fb9208f` |

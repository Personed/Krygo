# C11 builds against Krygo 0.7.1

[Release 0.7.1](https://github.com/Personed/Krygo/releases/tag/v0.7.1) · [Candidate c1fabe6](https://github.com/Personed/Krygo/commit/c1fabe6afd4a7801a0efed3fc581ff6cbf8bd4af) · [CI measurements](https://github.com/Personed/Krygo/actions/runs/50509258886) · [Reproduce locally](../../README.md#compare-two-c11-builds)

On the development VM, the program that transforms **100,000 multilingual labels** compiled in **166.08 ms**, down from **282.01 ms**. Its executable shrank from **162,048 to 31,584 bytes**. Median runtime fell from 31.26 to 27.49 ms. Both versions returned `1275000`.

The compiler builds Unicode ranges once with Cargo and emits only the conversion directions the program calls. Each range indexes a block of UTF-8 bytes. Scalar calls also use native C parameters and results. When both arms of a branch adjust a counter by a constant, the emitter selects the increment before doing a single checked addition. Optimized builds retain `-O2` and strip symbols at link time, so the size deltas include symbol removal. See [the backend guide](../../../docs/backends.md#native-applications) for the platform flags.

## How to read the tables

Each cell compares **0.7.1 → candidate**. Negative percentages indicate lower time or fewer bytes. Build times include invoking the Krygo CLI, C compilation and linking, with a new output each time and no incremental cache. The compiler itself was already built. Run times include startup. The [raw reports](#reports-and-raw-samples) include median absolute deviations (MAD) for each run time.

All five workloads use `--target host`. The [runner](../../compare_host.py) alternates the order within each pair after warm-up, runs the program tests and checks every result. The four hosts account for **300 timed builds and 1,200 timed executions**. Compare versions on the same host. Runner load, CPU, toolchain and timer overhead vary across systems.

## Linux x86-64

The development VM used GCC 14.2 on an AMD EPYC 9V45. CPU affinity was fixed with `taskset -c 2`. Each version had 12 measured builds and 60 executions per workload.

| Workload | Build ms | Build change | Bytes | Size change | Run ms | Run change |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Race | 83.19 → 56.30 | -32.3% | 17,104 → 14,512 | -15.2% | 13.712 → 10.238 | -25.3% |
| Fibonacci | 89.61 → 49.89 | -44.3% | 17,272 → 14,512 | -16.0% | 5.998 → 5.582 | -6.9% |
| Primes | 82.92 → 55.83 | -32.7% | 17,136 → 14,512 | -15.3% | 63.128 → 54.302 | -14.0% |
| Lap records | 181.58 → 125.61 | -30.8% | 22,376 → 18,944 | -15.3% | 17.619 → 14.470 | -17.9% |
| Multilingual labels | 282.01 → 166.08 | -41.1% | 162,048 → 31,584 | -80.5% | 31.261 → 27.490 | -12.1% |

The Linux CI runner used GCC 15.2 on an AMD EPYC 9V74. CI used six measured builds and 20 executions per version and workload on each operating system. Linux uses a [monotonic clock around fork and wait](../../measure.c).

| Workload | Build ms | Build change | Bytes | Size change | Run ms | Run change |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Race | 102.26 → 71.59 | -30.0% | 17,040 → 14,464 | -15.1% | 14.395 → 11.506 | -20.1% |
| Fibonacci | 114.16 → 67.50 | -40.9% | 17,200 → 14,464 | -15.9% | 7.169 → 7.166 | -0.1% |
| Primes | 102.96 → 72.15 | -29.9% | 17,040 → 14,464 | -15.1% | 70.541 → 61.068 | -13.4% |
| Lap records | 234.26 → 164.85 | -29.6% | 26,336 → 18,816 | -28.6% | 24.885 → 20.928 | -15.9% |
| Multilingual labels | 348.96 → 231.51 | -33.7% | 161,960 → 35,584 | -78.0% | 48.427 → 43.561 | -10.0% |

## Windows x86-64

The Windows runner used MinGW-w64 GCC 15.2. Programs without file operations skip the Win32 file API headers. The Windows and macOS timers include creation of the child process and capture of its output by Python.

| Workload | Build ms | Build change | Bytes | Size change | Run ms | Run change |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Race | 793.48 → 185.50 | -76.6% | 88,568 → 39,936 | -54.9% | 30.991 → 26.790 | -13.6% |
| Fibonacci | 836.49 → 185.74 | -77.8% | 109,523 → 40,448 | -63.1% | 18.378 → 15.691 | -14.6% |
| Primes | 815.08 → 203.51 | -75.0% | 88,568 → 39,936 | -54.9% | 114.693 → 74.228 | -35.3% |
| Lap records | 962.98 → 299.21 | -68.9% | 116,649 → 45,568 | -60.9% | 67.358 → 66.171 | -1.8% |
| Multilingual labels | 1011.58 → 339.01 | -66.5% | 186,455 → 61,952 | -66.8% | 115.022 → 100.705 | -12.4% |

## macOS ARM64

The macOS runner used a virtual Apple M1 and Apple Clang 21.0.

| Workload | Build ms | Build change | Bytes | Size change | Run ms | Run change |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Race | 155.82 → 129.53 | -16.9% | 51,336 → 33,736 | -34.3% | 25.940 → 19.702 | -24.0% |
| Fibonacci | 154.77 → 100.37 | -35.1% | 51,736 → 33,736 | -34.8% | 8.790 → 8.635 | -1.8% |
| Primes | 133.51 → 107.63 | -19.4% | 51,304 → 33,736 | -34.2% | 40.500 → 40.706 | +0.5% |
| Lap records | 253.67 → 205.24 | -19.1% | 52,584 → 50,856 | -3.3% | 64.750 → 30.955 | -52.2% |
| Multilingual labels | 353.31 → 244.36 | -30.8% | 102,392 → 67,144 | -34.4% | 74.862 → 56.860 | -24.0% |

## Interpreting runtime differences

All 20 host and workload combinations had shorter median builds and smaller executables. Runtime medians fell in 19 of 20 comparisons. Prime counting on macOS took 40.706 ms versus 40.500 ms before. The 0.206 ms difference is small relative to the respective MADs of 3.475 ms and 2.462 ms. Fibonacci on Linux CI was also effectively tied. These samples do not establish a speedup for every workload.

The largest runtime change was reading lap records on macOS. The C11 runtime owns stdin on one thread, so Linux and macOS now use buffered input without acquiring a lock per byte. On x86-64 the runtime can use a narrower remainder instruction for nonnegative inputs that fit in 32 bits. The checks for zero and signed overflow still run before the operation.

## Allocations and compiler size

On the development VM, the three scalar programs made zero direct calls to the instrumented allocator functions. Integer printing had previously made one call. The multilingual test went from 1,025,002 calls to 925,001. Fixed-width replacements can write directly to a single copy. These diagnostics run separately from the timed binaries. Calls inside system libraries are excluded. Every diagnostic run finished with zero live managed bytes.

The tables above measure **generated applications**. The following sizes are for the **Krygo compiler** built in release mode with the same Rust toolchain on each host. The candidate embeds compact case data and uses four Rust code generation units.

| Host | 0.7.1 bytes | Candidate bytes | Change |
| --- | ---: | ---: | ---: |
| Local Linux | 1,428,528 | 1,412,256 | -1.1% |
| Linux CI | 1,428,520 | 1,412,264 | -1.1% |
| Windows CI | 1,526,272 | 1,512,960 | -0.9% |
| macOS CI | 1,294,192 | 1,277,424 | -1.3% |

## Language comparison

These are median milliseconds for fresh processes in the [separate local language suite](candidate/summary.md), with nine runs per workload. Kotlin/JVM includes startup and JIT work. C11 uses `host` for the scalar cases and `native` for the lap records, which select the same C11 backend on Linux. The default Krygo backend remains `rust`.

| Implementation | Race | Fibonacci | Primes | Lap records |
| --- | ---: | ---: | ---: | ---: |
| Krygo C11 | 10.193 | 5.525 | 55.993 | 14.432 |
| Krygo rust | 13.829 | 5.806 | 55.203 | 14.047 |
| Kotlin/JVM | 55.009 | 43.185 | 109.814 | 153.751 |
| Rust | 8.430 | 3.576 | 55.976 | 3.330 |
| Python | 137.551 | 112.189 | 1190.399 | 28.378 |
| Go | 11.804 | 6.914 | 65.928 | 4.586 |
| C++ | 10.426 | 1.925 | 63.320 | 4.876 |

Each full suite below covers 34 combinations, 90 measured builds and 306 measured executions. The two local suites ran sequentially. Use the paired tables above to evaluate changes to Krygo.

## Reports and raw samples

The comparison starts at tag `v0.7.1` (`06abc23`). The candidate still reports the release version until a version bump. CI used temporary merge commit `98cbcf0`, with the same Git tree as `c1fabe6`. The JSON files identify exact revisions, toolchains and the digest of the generated lap data.

| Measurement | Summary | Raw data |
| --- | --- | --- |
| Local paired builds | [Report](local/summary.md) | [Samples](local/samples.json) |
| CI Linux paired builds | [Report](linux/summary.md) | [Samples](linux/samples.json) |
| CI Windows paired builds | [Report](windows/summary.md) | [Samples](windows/samples.json) |
| CI macOS paired builds | [Report](macos/summary.md) | [Samples](macos/samples.json) |
| Local language suite at 0.7.1 | [Report](baseline/summary.md) | [Samples](baseline/samples.json) |
| Local language suite after changes | [Report](candidate/summary.md) | [Samples](candidate/samples.json) |
| CI language suite after changes | [Report](ci-suite/summary.md) | [Samples](ci-suite/samples.json) |

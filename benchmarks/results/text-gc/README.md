# C11 build times, UTF-8 and garbage collection

[Baseline 7211ac3](https://github.com/Personed/Krygo/commit/7211ac38744e9ca78104b54a83d6c1787030acfa) · [Candidate baa8ea9](https://github.com/Personed/Krygo/commit/baa8ea93cdf4089d743dda3fe05b5342ac6ef7f9) · [CI run](https://github.com/Personed/Krygo/actions/runs/50529023053) · [Method](../../README.md#compare-two-c11-builds)

Both compilers identify themselves as 0.7.1. The baseline includes the collection changes in [#4](https://github.com/Personed/Krygo/pull/4). These measurements isolate the additional changes in [#5](https://github.com/Personed/Krygo/pull/5). They apply to programs built with `--target host` on the listed machines.

## Highlights

| Host | Build time | Lower build medians | Race feed | UTF-8 labels | Telemetry |
| --- | ---: | ---: | ---: | ---: | ---: |
| Linux CI | -12.0% | 9/9 | 3.17× | 1.87× | 1.27× |
| Windows CI | -10.0% | 9/9 | 3.70× | 2.36× | 1.66× |
| macOS CI | -2.1% | 5/9 | 4.63× | 1.95× | 1.42× |
| Linux VM | -9.1% | 7/9 | 4.91× | 1.58× | 1.15× |

Each build comparison includes the Krygo CLI, C compilation at `-O2` and linking. Each runtime includes startup of a fresh process. **Build time** uses the geometric mean of the nine per-program ratios of median build times, giving each program equal weight. A negative change means less time. **Speedup** is the old median divided by the new median. Values below 1× mean slower execution. All calculations use the original nanosecond samples.

The largest build regression was the macOS race feed. It took **153.60 → 187.68 ms (+22.2%)** to compile and **71.884 → 15.536 ms (4.63×)** to run. The largest relative execution regression was the Linux CI lap list, from 0.717 to 0.757 ms (+5.5%). Small changes can reflect measurement noise. For example, local lap parsing built in 153.63 and 153.56 ms. The table counts all lower medians, even when the rounded percentage is zero.

Both Linux hosts recorded **500,335 → 6,809 allocator calls** in telemetry. Including cached blocks increased the peak from 165,568 to 166,624 bytes (+0.6%). The multilingual feed used 2,098 extra bytes at its peak (+3.1%).

## Compilation

The compiler can omit text and floating-point helpers independently. Programs with no managed values can skip the final heap traversal. Pure scalar statements skip unnecessary collector checks. The C driver can pipe intermediate assembly to the assembler. Both revisions build a fresh output each time with the incremental cache disabled.

| Program | [Linux CI](linux/summary.md) | [Windows CI](windows/summary.md) | [macOS CI](macos/summary.md) | [Linux VM](local/summary.md) |
| --- | ---: | ---: | ---: | ---: |
| race | -21.2% | -17.3% | -5.4% | -18.3% |
| fib | -24.2% | -18.0% | +3.4% | -24.5% |
| primes | -20.4% | -15.5% | +3.5% | -19.6% |
| list | -6.7% | -8.1% | -12.5% | -3.9% |
| map | -16.8% | -13.3% | -11.9% | -10.7% |
| laps | -4.6% | -3.4% | -6.8% | 0.0% |
| utf8 | -4.7% | -1.6% | -8.0% | +4.5% |
| strings | -5.1% | -6.8% | +22.2% | -5.6% |
| gc | -0.2% | -4.0% | +1.0% | +1.4% |

## Execution

Each cell shows the baseline and candidate medians in milliseconds, followed by the speedup.

| Program | [Linux CI](linux/summary.md) | [Windows CI](windows/summary.md) | [macOS CI](macos/summary.md) | [Linux VM](local/summary.md) |
| --- | ---: | ---: | ---: | ---: |
| race | 10.106 → 10.313 (0.98×) | 20.991 → 21.203 (0.99×) | 16.805 → 16.646 (1.01×) | 11.517 → 11.766 (0.98×) |
| fib | 5.515 → 5.481 (1.01×) | 16.532 → 16.468 (1.00×) | 9.674 → 9.428 (1.03×) | 6.382 → 6.475 (0.99×) |
| primes | 50.541 → 50.344 (1.00×) | 77.734 → 75.889 (1.02×) | 39.750 → 40.242 (0.99×) | 61.954 → 61.835 (1.00×) |
| list | 0.717 → 0.757 (0.95×) | 8.740 → 8.661 (1.01×) | 3.356 → 3.284 (1.02×) | 0.994 → 1.017 (0.98×) |
| map | 2.305 → 1.961 (1.18×) | 11.999 → 11.393 (1.05×) | 3.405 → 3.478 (0.98×) | 2.246 → 2.113 (1.06×) |
| laps | 12.986 → 7.957 (1.63×) | 65.000 → 47.764 (1.36×) | 25.778 → 18.001 (1.43×) | 19.177 → 14.225 (1.35×) |
| utf8 | 26.505 → 14.148 (1.87×) | 99.035 → 41.958 (2.36×) | 44.997 → 23.069 (1.95×) | 38.737 → 24.570 (1.58×) |
| strings | 34.667 → 10.941 (3.17×) | 116.512 → 31.470 (3.70×) | 71.884 → 15.536 (4.63×) | 83.132 → 16.919 (4.91×) |
| gc | 19.822 → 15.592 (1.27×) | 62.728 → 37.806 (1.66×) | 20.123 → 14.130 (1.42×) | 31.026 → 27.044 (1.15×) |

- [Race feed](../../host/strings.kg) assembles 80,000 messages, trims Unicode whitespace, detects the finish flag and counts scalar values. The output is `6799862`. The runtime counts continuation bytes eight at a time, caches representable scalar counts and scans inwards when trimming. Immediate joins over list literals skip the temporary list.
- [UTF-8 labels](../../host/utf8.kg) transforms 100,000 names and cities with a four-byte delimiter, case expansion, joining and replacement. The output is `1275000`. Small conversions and replacements can use 128 bytes of local space before growing dynamically.
- [Telemetry](../../host/gc.kg) replaces 250,000 records in a 128-entry window and saves a snapshot every 4,096 updates. It reads nested sector data from both versions. The output is `62040586285`. This measures the full program, including record construction, lookups and collection.
- [Lap parsing](../../laps/main.kg), [lap lists](../../host/list.kg), [ordered maps](../../host/map.kg), [arithmetic](../../race/main.kg), [recursion](../../fib/main.kg) and [primes](../../primes/main.kg) remain in the suite. The nine programs can respond differently to compiler inlining, scheduling and process startup.

## Memory on Linux

The two Linux hosts recorded the same counts using separate instrumented executables. These counters do not affect the timed builds or runs. The collector can reuse a dead block of exactly the requested size through the next sweep. It retains at most 128 KiB including object headers and skips blocks with payloads above 512 bytes. The marker treats strings as leaves.

| Case | Allocator calls | Blocks reused | Collections | Active peak bytes | Reserved peak bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| laps | 400,001 → 3,703 | 396,298 | 381 → 381 | 66,180 → 66,180 | 66,180 → 66,792 |
| utf8 | 925,001 → 1,058 | 673,943 | 762 → 642 | 66,522 → 66,170 | 66,522 → 66,170 |
| strings | 240,005 → 3,704 | 156,300 | 925 → 811 | 67,531 → 67,611 | 67,531 → 69,629 |
| gc | 500,335 → 6,809 | 493,526 | 386 → 386 | 165,568 → 165,568 | 165,568 → 166,624 |
| list | 45 → 45 | 0 | 7 → 7 | 218,544 → 218,544 | 218,544 → 218,544 |
| map | 40 → 40 | 0 | 4 → 4 | 116,976 → 116,976 | 116,976 → 116,976 |

The calls column counts requests to `malloc`, `calloc` and `realloc` from generated code. Changes in calls can also come from avoiding temporary objects. The reserved peak includes both active and cached blocks. The original compiler had no cache. Peaks exclude allocator overhead, static tables and stack buffers. Per-process RSS samples are in the Linux JSON files. All instrumented runs ended with zero live managed bytes, and all candidate runs released the cache.

## Reproduction and raw samples

Use the [toolchain requirements](../../README.md#compare-two-c11-builds). From a clean checkout of the candidate, run the following commands.

```sh
git worktree add --detach ../krygo-base 7211ac38744e9ca78104b54a83d6c1787030acfa
python3 -m unittest discover -s benchmarks
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-base
```

CI used six timed builds and 20 fresh executions for each version and program. The local Linux VM used `taskset -c 2` and `--build-samples 12 --samples 60`. The runner alternates the order of the compilers and discards one warm-up per phase. Together the paired runs include **540 timed builds and 2,160 timed process executions**. The runner checks every output. [Python reference calculations](../../test_compare_host.py) independently verify the two new checksums.

| Environment | Report | Raw measurements |
| --- | --- | --- |
| Linux x86-64 CI | [Summary](linux/summary.md) | [Samples](linux/samples.json) |
| Windows x86-64 CI | [Summary](windows/summary.md) | [Samples](windows/samples.json) |
| macOS ARM64 CI | [Summary](macos/summary.md) | [Samples](macos/samples.json) |
| Linux x86-64 VM | [Summary](local/summary.md) | [Samples](local/samples.json) |
| Cross-language baseline, [CI run 50527104948](https://github.com/Personed/Krygo/actions/runs/50527104948) | [Summary](baseline/summary.md) | [Samples](baseline/samples.json) |
| Cross-language candidate, [CI run 50529023053](https://github.com/Personed/Krygo/actions/runs/50529023053) | [Summary](ci-suite/summary.md) | [Samples](ci-suite/samples.json) |

Each of the last two reports covers 34 configurations across four programs using Krygo, Rust, Python, Kotlin/JVM, Go and C++. Those jobs ran on separate machines. Use the paired reports to compare revisions. Each report includes compiler versions, sample counts and median absolute deviations of runtimes.

GitHub Actions recorded the temporary merge revisions `05c9928` and `e61e9c6`. Their source trees match the linked baseline and candidate. The local checkout IDs `64e4c97` and `e55476a` identify the same Git trees, `eca3083` and `4671e79` respectively. Windows files use LF endings in the repository.

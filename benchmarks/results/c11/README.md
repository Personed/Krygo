# C11 performance against Krygo 0.7.0

[Baseline cc9f53b](https://github.com/Personed/Krygo/commit/cc9f53b4040e6b3ead95dc25641a312ad406ddf9) · [Candidate c5d65c8](https://github.com/Personed/Krygo/commit/c5d65c8307ccf4c243693cb9fb8ece4d34494895) · [CI measurements](https://github.com/Personed/Krygo/actions/runs/50504719265/job/155835592254) · [Reproduce](../../README.md#compare-two-c11-builds)

The C11 backend processed **100,000 UTF-8 lap records in 16.52 ms** on the development VM, down from 31.16 ms. On GitHub Actions the same program went from 43.89 ms to 19.47 ms. Both versions printed `937487363`. The new code eliminated 900,002 allocator calls on each machine.

## Paired measurements

Times are medians in milliseconds per fresh process, including startup. Each pair ran the same source and input on one host, alternating the compiler that went first. A speedup of 2× means half the elapsed time.

| Workload | AMD / GCC 14 before → after | Speedup | Intel / GCC 15 before → after | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Race, 2 million rounds | 28.966 → 13.372 | 2.17× | 16.339 → 15.417 | 1.06× |
| Recursive Fibonacci | 37.576 → 5.797 | 6.48× | 34.699 → 5.651 | 6.14× |
| Primes through 1 million | 633.889 → 60.967 | 10.40× | 92.822 → 90.939 | 1.02× |
| Read and filter lap records | 31.162 → 16.524 | 1.89× | 43.892 → 19.470 | 2.25× |
| Transform 100,000 multilingual labels | 61.895 → 31.186 | 1.98× | 103.051 → 38.861 | 2.65× |

The two machines saw similar gains in recursion and text processing. Results for prime counting differed sharply. The original program was already much faster on the Intel runner. The CPU, compiler and operating environment all changed between machines, so these results cannot identify a single cause.

- **Development VM** ran 16 samples per version on an AMD EPYC 9V45 using GCC 14.2. The paired run used `taskset -c 2` to keep both versions on the same virtual CPU.
- **GitHub Actions** ran 12 samples per version on an Intel Xeon 6975P-C using GCC 15.2 and the runner's default CPU affinity. Its temporary merge revision `870386e` had the same source tree as `c5d65c8`.

All five paired tests explicitly use `--target host`. These timings apply to C11. On Linux x86-64, Krygo's `native` option selects C11 for the lap records and emits direct ELF for the three scalar cases. The default backend remains `rust`.

## Allocations and tradeoffs

Both hosts reported the same allocation counts. These come from separate instrumented executables. Timed builds contain no instrumentation.

| Workload | Allocator calls | Fewer calls | Total bytes requested | GC cycles | Peak managed bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Lap records | 1,300,004 → 400,002 | 69.2% | 81,066,870 → 25,066,773 | 986 → 381 | 66,236 → 66,180 |
| Multilingual labels | 2,925,006 → 1,025,002 | 65.0% | 179,800,432 → 59,050,168 | 2,106 → 762 | 67,265 → 66,522 |

The main memory improvement was fewer allocations and collections. Peak managed memory fell by just 0.08% and 1.10% respectively. Every diagnostic run ended with zero live managed bytes. The three scalar cases still make one allocator call each.

The two text programs took **10–19% longer to build** across the two hosts. The largest binary increase was the lap program on the Intel runner, from 21,912 to 26,336 bytes. The reports include build time, output size, timing variation and raw resident memory readings.

## Reports and raw samples

| Run | Report | Samples |
| --- | --- | --- |
| Paired C11, development VM | [Summary](local/summary.md) | [JSON](local/samples.json) |
| Paired C11, GitHub Actions | [Summary](actions/summary.md) | [JSON](actions/samples.json) |
| Full suite, 0.7.0 on development VM | [Summary](baseline/summary.md) | [JSON](baseline/samples.json) |
| Full suite, candidate on development VM | [Summary](candidate/summary.md) | [JSON](candidate/samples.json) |
| Full suite, candidate on GitHub Actions | [Summary](actions-suite/summary.md) | [JSON](actions-suite/samples.json) |

The full suite covers all 34 combinations including Kotlin/JVM, Rust, Python, Go and C++. Each full run used nine samples with the host's default CPU affinity. Use the paired measurements above to compare compiler revisions. The full suite ran separately and includes process startup, including the JVM or Node.js where applicable.

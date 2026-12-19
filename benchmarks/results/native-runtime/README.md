# Native execution after the 0.8 merge

[PR #7](https://github.com/Personed/Krygo/pull/7) · [Baseline 2431e67](https://github.com/Personed/Krygo/commit/2431e67637dbda441871bdc6407976b414a823af) · [Compiler a1c4b4e](https://github.com/Personed/Krygo/commit/a1c4b4ef64730d683c1d7240058ed34eb89d3d63) · [GitHub Actions run 54](https://github.com/Personed/Krygo/actions/runs/50535591490)

Process time fell **23.1% on Windows x86-64**, **29.1% on macOS ARM64** and **30.9% on Linux x86-64** across four programs on GitHub Actions. All twelve process medians fell. The biggest Windows gain came from race scoring (24.318 → 14.913 ms). On macOS the largest gain was in prime counting (75.663 → 46.405 ms).

## Results by platform

The baseline is the merge of [#6](https://github.com/Personed/Krygo/pull/6). Both compilers generate direct native executables for all four programs. The [earlier 0.8 comparison](../v0.8/README.md) used C11 as the Windows and macOS baseline. Its percentages answer a different question.

Each percentage below is the geometric mean of the four candidate-to-baseline ratios, minus one. Time ratios use process medians. Negative changes mean less time or fewer bytes.

| Runner | Build time | File size | Process time |
| --- | ---: | ---: | ---: |
| [Windows x86-64](windows/native/summary.md) | -0.5% | -5.4% | -23.1% |
| [macOS ARM64](macos/native/summary.md) | -6.2% | +0.0% | -29.1% |
| [Linux x86-64](linux/native/summary.md) | -1.5% | -22.4% | -30.9% |
| [Linux VM](local/native/summary.md) | +11.2% | -22.4% | -32.0% |

On Windows the Fibonacci executable shrank from 2,560 to 2,048 bytes. The other three stayed at 2,560 bytes. All four Mach-O files stayed at 33,298 bytes. CI build medians changed little on Windows and Linux. The local Linux VM recorded a higher aggregate build time, driven by prime counting (1.30 → 2.31 ms) and Fibonacci (0.99 → 1.35 ms).

## Process time by program

| Runner | Program | Before (ms) | After (ms) | Change | Speedup |
| --- | --- | ---: | ---: | ---: | ---: |
| Windows x86-64 | race | 24.318 | 14.913 | -38.7% | 1.63× |
| Windows x86-64 | fib | 14.467 | 11.551 | -20.2% | 1.25× |
| Windows x86-64 | primes | 86.513 | 81.132 | -6.2% | 1.07× |
| Windows x86-64 | calls | 13.730 | 10.476 | -23.7% | 1.31× |
| macOS ARM64 | race | 23.306 | 18.859 | -19.1% | 1.24× |
| macOS ARM64 | fib | 13.330 | 8.347 | -37.4% | 1.60× |
| macOS ARM64 | primes | 75.663 | 46.405 | -38.7% | 1.63× |
| macOS ARM64 | calls | 9.731 | 7.903 | -18.8% | 1.23× |
| Linux x86-64 | race | 26.732 | 17.152 | -35.8% | 1.56× |
| Linux x86-64 | fib | 12.417 | 7.508 | -39.5% | 1.65× |
| Linux x86-64 | primes | 118.950 | 117.728 | -1.0% | 1.01× |
| Linux x86-64 | calls | 10.953 | 6.493 | -40.7% | 1.69× |
| Linux VM | race | 17.000 | 8.498 | -50.0% | 2.00× |
| Linux VM | fib | 7.998 | 5.592 | -30.1% | 1.43× |
| Linux VM | primes | 72.633 | 67.627 | -6.9% | 1.07× |
| Linux VM | calls | 5.960 | 3.911 | -34.4% | 1.52× |

- [Race](../../race/main.kg) runs two million scoring rounds. Constant updates can select the increment before a single checked addition.
- [Fibonacci](../../fib/main.kg) computes both recursive results. The base case returns the argument before allocating a frame.
- [Primes](../../primes/main.kg) checks odd divisors up to the square root. The loop exits at the first false condition. Starting at three and adding two with overflow checks keeps the divisor positive.
- [Calls](../../calls/main.kg) applies a small scoring helper six million times. Both revisions inline the helper. The candidate can use immediate operands and pass temporary values through registers.

## Where C11 still helps

The ten-program C11 suite provides a control. The geometric mean of process times changed by +0.1% on Windows, +1.1% on macOS and less than 0.1% on Linux CI. All measured C11 file sizes stayed the same.

For prime counting on Windows, the candidate still took **81.132 ms** with direct code and **72.329 ms** with C11. On Linux CI the medians were **117.728 ms** and **73.252 ms**. On macOS the corresponding medians were **46.405 ms** and **59.087 ms**. The C11 and native suites run in separate phases on the same machine, so these figures provide context. Only the two revisions within each backend are interleaved.

## Reports and raw samples

| Runner | Native, four programs | C11, ten programs |
| --- | --- | --- |
| Windows x86-64 | [Report](windows/native/summary.md) · [JSON](windows/native/samples.json) | [Report](windows/summary.md) · [JSON](windows/samples.json) |
| macOS ARM64 | [Report](macos/native/summary.md) · [JSON](macos/native/samples.json) | [Report](macos/summary.md) · [JSON](macos/samples.json) |
| Linux x86-64 | [Report](linux/native/summary.md) · [JSON](linux/native/samples.json) | [Report](linux/summary.md) · [JSON](linux/samples.json) |
| Linux VM | [Report](local/native/summary.md) · [JSON](local/native/samples.json) | [Report](local/summary.md) · [JSON](local/samples.json) |

The [Linux language comparison](ci-suite/summary.md) and [raw samples](ci-suite/samples.json) cover 34 configurations across Krygo, Rust, C++, Go, Python and Kotlin/JVM. This separate suite rotates the execution order over nine launches per configuration. Its JVM and Node.js timings include startup.

## Measurement and reproduction

The [paired runner](../../compare_host.py) builds both compilers in release mode. Each pair uses the same runner, workload, input and expected answer. After one discarded pass per phase, each version starts an equal number of pairs. CI measures six fresh builds and 20 launches per version and program. The extra Linux VM run uses 12 builds and 60 launches per version and program with CPU affinity restricted to one logical CPU. Each execution includes process startup, output and exit. Individual reports give the median absolute deviation. Small differences can reflect scheduling noise on shared runners.

CI tested the pull request merge `72f3e04bcc88b18b88f43674223510601f3945ef`. Its Git tree `f20ba5443451b6d261157aaeb7c5289b9b9af047` matches the compiler commit used for the local run. The source programs and benchmark runner are unchanged between revisions.

From a clone containing both commits, use two clean worktrees and the [benchmark prerequisites](../../README.md#compare-two-c11-builds). On Windows use `python` in place of `python3`.

```sh
git worktree add --detach ../krygo-base 2431e67637dbda441871bdc6407976b414a823af
git worktree add --detach ../krygo-native a1c4b4ef64730d683c1d7240058ed34eb89d3d63
cd ../krygo-native
cargo fetch --locked
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-base
```

For the extended Linux run, use `taskset -c 2 python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-base --build-samples 12 --samples 60` with an available logical CPU.

In the checkout containing the archive, run `python3 benchmarks/results/native-runtime/verify.py`. It validates revisions, workload answers, input hashes, sample counts and heap diagnostics, then checks the generated summaries and both native tables against the JSON files. Text files use LF line endings.

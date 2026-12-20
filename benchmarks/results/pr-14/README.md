# Krygo runtime fixes in PR #14

[PR #14](https://github.com/Personed/Krygo/pull/14) · [CI run](https://github.com/Personed/Krygo/actions/runs/50661623452) · [All medians, spreads and pair counts](comparison.csv) · [Previous measurements](../pr-13/README.md)

**All four regressions identified after PR #13 reversed in this run.** Against v1.0.1, updating and summing large lists took 22.5% to 65.9% less time and Vértice took 14.9% to 21.4% less time. Linux Fibonacci fell from 3.110 to 2.763 ms. Race on macOS ARM64 fell from 17.335 to 10.179 ms. The compiler binary grew by 0.9% to 1.7% compared with PR #13.

## Process time against PR #13

Each percentage compares the candidate with the same program on the PR base. Negative values mean less time. Both list cases in the first two tables use 2,097,152 entries. The championship runs 180 seasons and 720 races. The other two programs compute `fib(31)` and simulate 2,000,000 rounds.

| Platform | List update and sum | Inspect latest | Vértice | Fibonacci | Race |
| --- | ---: | ---: | ---: | ---: | ---: |
| Linux | -67.8% | -52.1% | -27.1% | -23.0% | -54.8% |
| Windows | -47.6% | -17.8% | -22.5% | -5.7% | -36.5% |
| macOS | -42.3% | -23.4% | -16.2% | -9.9% | -48.9% |

For the large update and sum, the [Linux samples](linux/large/samples.json) show median peak resident memory of **18.20 → 2.16 MiB** per process. This metric includes the runtime and excludes the compiler.

The list series and the 40-pair repeat of Fibonacci and Race ran on the same machine per platform. Vértice used 20 pairs in the full suite. A [separate Linux check](linux/fib-map/summary.md) measured Fibonacci at 2.565 → 2.136 ms (−16.7%) on an Intel Xeon 6975P-C. Across the [AMD EPYC 9V45](linux/rust/summary.md), [Xeon Platinum 8370C](linux/repeat/summary.md) and Xeon 6975P-C runs, PR #14 finished all 120 Fibonacci pairs sooner.

## Process time against v1.0.1

The same workflow rebuilt v1.0.1 on each platform and measured both compilers together again. These are direct comparisons. Each cell uses 40 launches per version.

| Platform | List update and sum | Inspect latest | Vértice | Fibonacci | Race |
| --- | ---: | ---: | ---: | ---: | ---: |
| Linux | -65.9% | -47.7% | -14.9% | -11.2% | -58.1% |
| Windows | -43.7% | -13.8% | -19.4% | -4.0% | -38.0% |
| macOS | -22.5% | -20.5% | -21.4% | -3.8% | -41.3% |

PR #14 recorded a shorter median in all 15 process comparisons and 14 of the 15 builds. Building the large `list` program on macOS took 1.9% longer. The smallest runtime difference, Fibonacci on macOS, favored the candidate in only 22 of 40 pairs. Its 0.253 ms gap is smaller than the baseline dispersion, so the evidence of a speedup there is weak.

### Absolute times against v1.0.1

Each cell gives v1.0.1 → PR #14. The count records how often PR #14 finished the paired run sooner. The build column uses six fresh builds per version including code generation, rustc and linking. Each workload links to its report and median absolute deviations.

| Platform | Program | Process (ms) | Faster pairs | Build (ms) |
| --- | --- | ---: | ---: | ---: |
| Linux | [list](linux/stable/large/summary.md) | 15.781 → 5.376 (-65.9%) | 40/40 | 418.338 → 359.658 (-14.0%) |
| Linux | [inspect](linux/stable/large/summary.md) | 3.322 → 1.738 (-47.7%) | 40/40 | 398.979 → 365.878 (-8.3%) |
| Linux | [vertice](linux/stable/programs/summary.md) | 92.705 → 78.859 (-14.9%) | 35/40 | 1483.848 → 939.260 (-36.7%) |
| Linux | [fib](linux/stable/programs/summary.md) | 3.110 → 2.763 (-11.2%) | 40/40 | 403.966 → 363.560 (-10.0%) |
| Linux | [race](linux/stable/programs/summary.md) | 13.423 → 5.623 (-58.1%) | 40/40 | 397.300 → 355.032 (-10.6%) |
| Windows | [list](windows/stable/large/summary.md) | 21.090 → 11.883 (-43.7%) | 40/40 | 783.607 → 684.930 (-12.6%) |
| Windows | [inspect](windows/stable/large/summary.md) | 10.725 → 9.246 (-13.8%) | 40/40 | 764.108 → 700.806 (-8.3%) |
| Windows | [vertice](windows/stable/programs/summary.md) | 199.714 → 161.050 (-19.4%) | 40/40 | 2590.262 → 1659.474 (-35.9%) |
| Windows | [fib](windows/stable/programs/summary.md) | 10.552 → 10.125 (-4.0%) | 36/40 | 774.399 → 695.334 (-10.2%) |
| Windows | [race](windows/stable/programs/summary.md) | 20.800 → 12.892 (-38.0%) | 40/40 | 765.821 → 682.720 (-10.9%) |
| macOS | [list](macos/stable/large/summary.md) | 12.024 → 9.319 (-22.5%) | 40/40 | 857.155 → 873.155 (+1.9%) |
| macOS | [inspect](macos/stable/large/summary.md) | 6.213 → 4.936 (-20.5%) | 33/40 | 617.082 → 609.097 (-1.3%) |
| macOS | [vertice](macos/stable/programs/summary.md) | 110.080 → 86.558 (-21.4%) | 39/40 | 2113.885 → 1289.654 (-39.0%) |
| macOS | [fib](macos/stable/programs/summary.md) | 6.659 → 6.406 (-3.8%) | 22/40 | 480.574 → 442.085 (-8.0%) |
| macOS | [race](macos/stable/programs/summary.md) | 17.335 → 10.179 (-41.3%) | 39/40 | 477.393 → 404.542 (-15.3%) |

## What changed

- The Rust backend can feed a pure integer sequence directly into the existing snapshot update and sum. It first checks that generating every element succeeds, so an overflow in the producer still takes precedence over an update error. Repeated modular products can carry their residue forward. For last-item sums, four partial sums can advance independently once the compiler proves that every prefix fits. Empty loops preserve the original state and nonempty loops leave the last value available.
- A match arm can transfer its owned payload into a variable on the last use. The Vértice terminal uses this for the new player profile after each command. The harness checks the entire [championship transcript](../../vertice.py).
- A small pure function with two recursive calls can expand one more level, up to 63 bodies. The call order, checked arithmetic and recursion algorithm stay the same.
- For a modular recurrence, the backend checks a two-step bound at loop entry and computes the next state while the current one is consumed. This allows work on the odd and even iterations to overlap. The loop body still sees every state and index in order. Unproven bounds and additional writes to the state retain the signed, checked loop.

## Controls against PR #13

Across ten programs, the median build time on macOS increased by 3.4% in the full suite and 2.5% in the repeat. The clean build of the compiler itself took 7.1% longer there.

The first four columns after the platform give the median percentage change across the same ten programs, weighting them equally. Each program used 6 builds and 20 launches per version in the full suite, then 8 builds and 40 launches in a different order on a second runner. The final columns measure the Krygo compiler itself using four clean builds per version.

| Platform | Build | Process | Repeat build | Repeat process | Clean compiler build (s) | Compiler bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Linux | +0.5% | -0.5% | +0.1% | 0.0% | 13.657 → 13.583 (-0.5%) | 1,153,096 → 1,163,312 (+0.9%) |
| Windows | +0.6% | -0.4% | +0.8% | -0.2% | 21.769 → 20.225 (-7.1%) | 997,888 → 1,007,616 (+1.0%) |
| macOS | +3.4% | -1.5% | +2.5% | -1.0% | 15.810 → 16.928 (+7.1%) | 984,016 → 1,000,544 (+1.7%) |

Each entry below gives **full suite / repeat** for process time. At 4,096 entries, process startup can dominate both list cases. Their 120-pair measurements are linked below. On macOS, small `inspect` rose by 11.4% and 10.9% in the two broad suites, and measured 2.1% lower in the [dedicated 120-pair series](macos/original/summary.md). The differences were smaller than the median absolute deviations in all three series. The large-input improvement should not be extrapolated to small lists.

| Program | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| `race` | -58.5% / -54.8% | -37.2% / -36.5% | -46.5% / -48.9% |
| `fib` | -18.2% / -23.0% | -5.0% / -5.7% | -8.0% / -9.9% |
| `primes` | 0.0% / +0.1% | -0.5% / 0.0% | -2.0% / -0.2% |
| `laps` | +0.2% / -0.1% | +0.3% / -0.9% | -6.5% / -0.9% |
| `utf8` | -2.4% / -0.1% | +0.8% / -0.2% | -1.0% / +2.6% |
| `list` | -2.2% / -4.5% | -0.2% / -0.9% | +2.1% / -1.2% |
| `map` | -0.8% / +1.1% | -0.7% / +0.3% | +14.5% / 0.0% |
| `strings` | 0.0% / +0.3% | -0.6% / 0.0% | -4.6% / -11.4% |
| `gc` | -0.2% / +0.2% | +0.6% / +1.1% | -0.8% / -1.4% |
| `inspect` | +0.4% / 0.0% | +0.6% / -0.2% | +11.4% / +10.9% |

### Reports and samples

| Platform | Large lists | Small lists | Project | Main | Repeat | C11 | Native | Commands | Clean builds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Linux x86-64 | [Lists](linux/large/summary.md) | [4,096](linux/original/summary.md) | [Vértice](linux/vertice/summary.md) | [Rust](linux/rust/summary.md) | [Repeat](linux/repeat/summary.md) | [C11](linux/host/summary.md) | [Native](linux/native/summary.md) | [Tools](linux/tools/summary.md) | [Compiler](linux/rebuild.json) |
| Windows x86-64 | [Lists](windows/large/summary.md) | [4,096](windows/original/summary.md) | [Vértice](windows/vertice/summary.md) | [Rust](windows/rust/summary.md) | [Repeat](windows/repeat/summary.md) | [C11](windows/host/summary.md) | [Native](windows/native/summary.md) | [Tools](windows/tools/summary.md) | [Compiler](windows/rebuild.json) |
| macOS ARM64 | [Lists](macos/large/summary.md) | [4,096](macos/original/summary.md) | [Vértice](macos/vertice/summary.md) | [Rust](macos/rust/summary.md) | [Repeat](macos/repeat/summary.md) | [C11](macos/host/summary.md) | [Native](macos/native/summary.md) | [Tools](macos/tools/summary.md) | [Compiler](macos/rebuild.json) |

Each `summary.md` has its raw `samples.json` in the same directory. The [CSV](comparison.csv) includes the baseline and relative path for every metric. The harness discards a warm-up and alternates execution order. It validates the expected answer outside the timed interval. Changes are `100 × (candidate median / baseline median − 1)`. Keep each pair on its own runner. Differences smaller than the observed spread warrant caution.

## Reproduction

The measurements come from the second code revision of [PR #14](https://github.com/Personed/Krygo/pull/14). The [first pass](https://github.com/Personed/Krygo/actions/runs/50660528615) used a single running residue for sums and one state update at a time. On macOS its large `inspect` median was within 0.5% of v1.0.1, with 17 of 40 faster pairs. The tables here use only the [subsequent run](https://github.com/Personed/Krygo/actions/runs/50661623452).

The [candidate](https://github.com/Personed/Krygo/commit/366be6af30fba8cc21019a0b91b9e503d5b78a4c) and [CI test merge](https://github.com/Personed/Krygo/commit/aed98be6baab133fcb48c8ac28b472285bcb9727) share the same source tree. The [PR base](https://github.com/Personed/Krygo/commit/79289b99625a3c0394d971b100ee22a54bd3406d) adds the previous report to [PR #13](https://github.com/Personed/Krygo/pull/13). The second baseline is [v1.0.1](https://github.com/Personed/Krygo/commit/8effbd07b3a1e4e2b0913b816d2af47060ce81dc). The program sources, inputs and expected answers are unchanged. The focused Rust selector accepts the existing Vértice workload.

Run `python3 -X utf8 benchmarks/results/pr-14/verify.py` on the checkout containing this archive. It checks revisions, sample counts, expected answers, input hashes, per-suite reports, the CSV and the tables above.

To repeat the focused comparisons, start with a clean checkout of `366be6a` and use [the benchmark prerequisites](../../README.md#compare-two-c11-builds). For Windows, use `python` in place of `python3`.

```sh
git worktree add --detach ../krygo-101 8effbd07b3a1e4e2b0913b816d2af47060ce81dc
git worktree add --detach ../krygo-pr13 79289b99625a3c0394d971b100ee22a54bd3406d
cargo fetch --locked
cargo fetch --locked --manifest-path ../krygo-101/Cargo.toml
cargo fetch --locked --manifest-path ../krygo-pr13/Cargo.toml
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-101 --large-lists --samples 40 --out target/focused/stable/large
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-101 --rust-cases race fib vertice --samples 40 --out target/focused/stable/programs
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-pr13 --large-lists --samples 40 --out target/focused/large
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-pr13 --with-rust --with-vertice
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-pr13 --rust-cases race primes gc list inspect fib map strings utf8 laps --build-samples 8 --samples 40 --out target/focused/repeat
```

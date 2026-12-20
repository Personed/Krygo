# Krygo after PR #13 compared with v1.0.1

[Paired CI run](https://github.com/Personed/Krygo/actions/runs/50657459792) · [All medians and spreads (CSV)](comparison.csv) · [Raw samples](#reports-and-raw-data) · [Reproduce the comparison](#verification)

**The default Rust backend built 29 of 30 program and platform combinations in less time.** In the main run, eight of ten programs had a lower median process time on each system. A second runner on each platform confirmed the overall reduction in build and process times. Two workloads took longer on all three systems. Updating a list with two million entries was 13.0% to 24.7% slower. Vértice built in roughly a third less time and took 4.3% to 9.9% longer to run its championship.

## Default backend

Each cell is the median of ten percentage changes, one per program. **Negative means less time.** The first run used 6 builds and 20 launches per version and program. The repeat used 8 builds and 40 launches on a separate runner. The compiler's own build and the Vértice project are measured separately.

| System | Build | Run | Repeat build | Repeat run |
| --- | ---: | ---: | ---: | ---: |
| Linux | -12.4% | -12.3% | -12.1% | -14.5% |
| Windows | -10.9% | -11.2% | -11.8% | -12.8% |
| macOS | -7.5% | -13.5% | -8.8% | -12.7% |

The only build increase was `inspect` on macOS (+0.2%). Its repeat decreased by 16.3%. All 30 builds took less time in the repeat. The repeat changed the workload order. Each compared both compilers on the same runner, alternating which went first.

### Process time by workload

Each cell gives **first run / repeat**, including process startup. The [program definitions](../../README.md) describe the inputs and expected outputs.

| Program | Linux x86-64 | Windows x86-64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| `race` | -4.6% / -5.3% | -5.3% / -5.0% | +11.3% / +21.2% |
| `fib` | +12.9% / +4.6% | +0.1% / -0.1% | -2.2% / +1.5% |
| `primes` | -31.5% / -31.7% | -28.7% / -28.6% | -15.9% / -15.3% |
| `laps` | -24.8% / -22.4% | -37.4% / -37.6% | -29.0% / -31.6% |
| `utf8` | -18.3% / -23.8% | -17.1% / -23.6% | -30.3% / -32.2% |
| `list` | +0.2% / +0.9% | -0.1% / +0.2% | +6.9% / -1.6% |
| `map` | -38.3% / -18.8% | +1.1% / -2.9% | -11.1% / -10.2% |
| `strings` | -14.2% / -10.3% | -20.2% / -20.7% | -29.4% / -23.0% |
| `gc` | -10.5% / -20.3% | -30.5% / -30.5% | -38.4% / -27.4% |
| `inspect` | -0.3% / +0.7% | -1.6% / -0.6% | -3.2% / +4.9% |

- **Consistent improvements.** Both runs on all three systems showed lower medians for `primes`, `laps`, `utf8`, `strings` and `gc`. Reading 100,000 lap records took 22.4% to 37.6% less time across the six measurements.
- **Fibonacci on Linux.** The Intel Xeon 6975P-C went from 2.296 to 2.591 ms. The AMD EPYC 7763 went from 3.049 to 3.189 ms. A [third run on an EPYC 9V45](linux/fib-map/summary.md) measured 1.864 to 1.965 ms (+5.5%) over 60 pairs. The map workload improved on all three Linux hosts.
- **Race on macOS.** The candidate took longer in 19 of 20 pairs and 38 of 40 pairs. The same program ran faster on Linux and Windows. Windows map results changed direction between runs, so the data do not establish a consistent gain there.

## Vértice championship

The [Vértice terminal](../../../examples/vertice/main.kg) ran 180 seasons and 720 races per process. Every run matched the [reference transcript](../../vertice.py). The last column counts launches where the candidate took longer than its paired baseline. Each cell with two times shows v1.0.1 → PR #13.

| System | Build (ms) | Run (ms) | Slower runs |
| --- | ---: | ---: | ---: |
| Linux | 1109.978 → 705.760 (-36.4%) | 65.565 → 72.073 (+9.9%) | 20/20 |
| Windows | 2068.717 → 1384.767 (-33.1%) | 153.893 → 164.565 (+6.9%) | 15/20 |
| macOS | 1704.576 → 1088.511 (-36.1%) | 92.671 → 96.679 (+4.3%) | 15/20 |

The macOS difference of 4.0 ms is smaller than the median absolute deviation of either series (6.6 and 6.1 ms). The Linux difference was 6.5 ms, compared with deviations of 0.43 and 0.20 ms. Treat the macOS estimate with more caution.

## Small and large lists

The same two programs ran with two values for `record`. `inspect` reads the most recent lap after each append. `list` updates the times and sums both the original and updated lists. The original workload used 120 paired launches per platform. The larger workload used 40. At 2,097,152 entries, `list` took longer in 116 of 120 pairs across the three systems. The case with 4,096 entries did not show this pattern.

| System | Entries | Inspect time | Update and sum time | Slower update runs |
| --- | ---: | ---: | ---: | ---: |
| Linux | [4,096](linux/original/summary.md) | +0.06% | +0.51% | 65/120 |
| Linux | [2,097,152](linux/large/summary.md) | +5.87% | +14.57% | 40/40 |
| Windows | [4,096](windows/original/summary.md) | -0.45% | +0.22% | 53/120 |
| Windows | [2,097,152](windows/large/summary.md) | +4.03% | +13.03% | 38/40 |
| macOS | [4,096](macos/original/summary.md) | -2.19% | -1.18% | 59/120 |
| macOS | [2,097,152](macos/large/summary.md) | +18.65% | +24.67% | 38/40 |

## Compiler size and project checks

The CLI shrank on all three systems. The last column gives the median change in **generated executable size** across the ten default-backend programs. Cargo times cover four clean release builds of Krygo per revision. The uncached `krygo check` workload uses 49 modules in 24 local packages.

| System | CLI bytes | Clean Cargo build (s) | Check (ms) | Program size change |
| --- | ---: | ---: | ---: | ---: |
| Linux | 1,168,400 → 1,153,096 (-1.3%) | 12.206 → 12.182 (-0.2%) | 6.244 → 5.924 (-5.1%) | +0.42% |
| Windows | 1,014,272 → 997,888 (-1.6%) | 12.396 → 12.422 (+0.2%) | 23.048 → 22.289 (-3.3%) | +0.60% |
| macOS | 1,017,056 → 984,016 (-3.2%) | 14.971 → 13.925 (-7.0%) | 14.189 → 13.475 (-5.0%) | +0.00% |

The clean Cargo builds on macOS ranged from 13.2 to 20.1 seconds for the baseline and 13.1 to 17.9 seconds for the candidate. Treat the clean build estimate with caution given the spread and the four samples per version. The remaining ten project commands, including incremental edits, are in the Tools reports below.

## C11 and direct native controls

Times are median changes across ten C11 programs or four direct native programs. All direct native executable pairs had matching SHA-256 values. In those pairs timing differences reflect variation in measurements of identical binaries. Different hashes can also reflect build metadata.

| System | Backend | Build | Run | Identical executable pairs |
| --- | --- | ---: | ---: | ---: |
| Linux | [C11](linux/host/summary.md) | -0.18% | -0.03% | 10/10 |
| Linux | [Native](linux/native/summary.md) | +0.46% | -0.03% | 4/4 |
| Windows | [C11](windows/host/summary.md) | +0.42% | -0.59% | 7/10 |
| Windows | [Native](windows/native/summary.md) | -1.12% | -0.14% | 4/4 |
| macOS | [C11](macos/host/summary.md) | -0.03% | +0.88% | 10/10 |
| macOS | [Native](macos/native/summary.md) | +1.08% | +1.75% | 4/4 |

## Reports and raw data

Each linked program or project report has a sibling `samples.json` with all timings in nanoseconds. The [CSV](comparison.csv) gives the median and median absolute deviation (MAD) in milliseconds or bytes for each workload and metric, together with the source path. The Linux C11 report includes allocation counts and managed heap peaks from separate instrumented runs.

| Platform | Main | Repeat | Project | Commands | Compiler |
| --- | --- | --- | --- | --- | --- |
| Linux x86-64 | [Rust](linux/rust/summary.md) | [Rust](linux/repeat/summary.md) | [Vértice](linux/vertice/summary.md) | [Tools](linux/tools/summary.md) | [Clean builds](linux/rebuild.json) |
| Windows x86-64 | [Rust](windows/rust/summary.md) | [Rust](windows/repeat/summary.md) | [Vértice](windows/vertice/summary.md) | [Tools](windows/tools/summary.md) | [Clean builds](windows/rebuild.json) |
| macOS ARM64 | [Rust](macos/rust/summary.md) | [Rust](macos/repeat/summary.md) | [Vértice](macos/vertice/summary.md) | [Tools](macos/tools/summary.md) | [Clean builds](macos/rebuild.json) |

## Verification

On 20 December 2026, [PR #13](https://github.com/Personed/Krygo/pull/13) ran against the [v1.0.1 tag](https://github.com/Personed/Krygo/commit/8effbd07b3a1e4e2b0913b816d2af47060ce81dc). The [test merge](https://github.com/Personed/Krygo/commit/d82513da84ac01270cb2a52787cd1ef758836259) and [merge on main](https://github.com/Personed/Krygo/commit/e4c153826869e2ba475a7c8d894e1ba3853f35a8) share tree `de50e4e8b77f05bfd8bcdf8660a12772a8e5ddb5`. The benchmark programs, harness and expected results were unchanged. The archive includes only paired measurements against v1.0.1 from this run. The [post-merge verification](https://github.com/Personed/Krygo/actions/runs/50658271147) passed on all three systems.

For each program and metric, the change is `100 × (candidate median / baseline median − 1)`. Aggregate changes give every program equal weight. Warm-ups are excluded. Times include launch and, for builds, code generation and linking. Compare each pair within its own runner. CPU, operating system and toolchain details appear in the individual reports.

Run `python3 -X utf8 benchmarks/results/pr-13/verify.py` from the repository root to check the archived revisions, workload answers, input digests, sample counts, per-suite reports, tables and CSV. To collect a new series, use the [paired commands](../../README.md#check-list-processing-and-compiler-builds) with [the merged source](https://github.com/Personed/Krygo/tree/e4c153826869e2ba475a7c8d894e1ba3853f35a8) and a clean v1.0.1 checkout. The extra Linux series uses `--rust-cases fib map --samples 60`.

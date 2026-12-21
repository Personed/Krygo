# PR 17 · Windows HTTP and macOS build retests

[Paired samples](retest.csv) · [Original run](https://github.com/Personed/Krygo/actions/runs/50745830356) · [Winsock change](https://github.com/Personed/Krygo/commit/dc339d4bc6fbe61a79794da950a576c7a42242a2) · [Comparison run](https://github.com/Personed/Krygo/actions/runs/50751429928)

Each percentage compares a candidate median with [1.1.0](https://github.com/Personed/Krygo/commit/e4d6d2234defff1e7d7df68f0929e595ad69afde) on the same runner. Positive values mean more time. **Bold** changes meet both [warning thresholds](../../regressions.py), a median increase of at least 10% and slower results in at least 75% of pairs. Results from different runners are shown separately.

## Windows x64

With one client, four rounds of `/health` took 15.8% and 30.9% longer on [19f5ae6](https://github.com/Personed/Krygo/commit/19f5ae6038c780534829c6868ffe9b887711638d) in two runs. The longer series did not repeat that warning. On dc339d4, a plain single-request listener prepares both timeouts once. It checks inheritance on the first accepted socket and falls back to explicit settings if necessary. The [Windows test](https://github.com/Personed/Krygo/actions/runs/50751429928/job/156609038751) confirmed inheritance on successive sockets and checked the deadline for later fragments.

Each round uses 200 fresh loopback connections. Wall time covers the batch. The p95 is the 190th request time after sorting. The 12-round balanced series rotates all six servers to cover each position and predecessor. The separate 18-round phase probe rotates three launches, including a second copy of the identical baseline binary.

| dc339d4 · `/health` | [First runner](https://github.com/Personed/Krygo/actions/runs/50751429928/job/156609038798) · wall | First · p95 | [Retest](https://github.com/Personed/Krygo/actions/runs/50751429928/job/156613098426) · wall | Retest · p95 |
| --- | ---: | ---: | ---: | ---: |
| 1 client · 4 alternating | -33.6% | -52.8% | -0.9% | +4.6% |
| 1 client · 12 alternating | +1.7% | +5.9% | +20.6% | +2.0% |
| 1 client · 12 balanced | +6.1% | **+10.1%** | -19.7% | 0.0% |
| 1 client · 18 phase probe | **+16.8%** | +14.6% | -13.9% | -0.7% |
| 8 clients · 4 alternating | **+35.0%** | **+166.4%** | -16.2% | -54.1% |
| 8 clients · 12 alternating | -8.1% | -21.4% | +18.8% | +310.8% |
| 8 clients · 12 balanced | +0.7% | +8.8% | +2.1% | +0.0% |
| 8 clients · 18 phase probe | +1.8% | +4.1% | -5.4% | -7.6% |

In the first phase probe with one client, wall time was 16.8% higher than the first baseline and 2.2% higher than its identical copy. The baselines differed by 14.3%. All 290 candidate delays of 8 ms or more were in client setup through connect. The second baseline had 289 such delays. These observations do not isolate a server cost.

The retest had no HTTP warnings. At eight clients, the 12-round alternating p95 rose from 4.912 ms to 20.179 ms. Eight of twelve pairs were slower, one short of the threshold. The balanced p95 was nearly unchanged and the phase probe measured a 7.6% decrease. The spread makes any claim of a consistent speedup premature.

The Rust build of `map` measured +4.2% on the first build runner and +18.3% on the second. The latter had six of eight slower pairs. Both measurements include compilation and linking.

## macOS ARM64

All four original build warnings on 19f5ae6 fell below the warning threshold on their respective [build](https://github.com/Personed/Krygo/actions/runs/50745830356/job/156605321774) and [large-list](https://github.com/Personed/Krygo/actions/runs/50745830356/job/156608902523) retests. The large-list retest also flagged `inspect` against **1.0.2** (+12.5%). That comparison uses a different baseline and is excluded from the 1.1.0 table and CSV.

| Build vs 1.1.0 | 19f5ae6 | 19f5ae6 retest | dc339d4 |
| --- | ---: | ---: | ---: |
| Rust `utf8` | **+10.1%** | -2.0% | +11.4% |
| Rust `list` | **+20.4%** | -6.2% | +7.2% |
| C11 `utf8` | **+11.2%** | -13.9% | +8.3% |
| Rust large `inspect` | **+10.9%** | -3.5% | +0.6% |
| Rust `fib` | -4.8% | **+19.1%** | +4.9% |
| Rust `primes` | +0.4% | **+11.6%** | -11.9% |
| C11 `fib` | +6.1% | **+10.8%** | +1.1% |
| C11 `inspect` | +3.1% | +12.0% | **+13.0%** |

On dc339d4, the independent eight-build series flagged Rust `primes` (+16.2%) and `strings` (+10.6%). The six-build series measured −11.9% and −3.2% respectively. The C11 `inspect` build flagged +13.0% with five of six pairs slower.

The macOS HTTP confirmation flagged p95 for `/health` with eight clients (+10.4%) and `/profile` with 32 clients (+16.0%). The 18-round probe measured −0.7% and +7.5% against the first baseline and −8.3% and −0.2% against its identical copy.

## Reading the samples

The CSV includes Windows HTTP timings for both revisions, macOS HTTP timings for dc339d4 and the paired builds discussed here. Each artifact number identifies the exact upload within the linked run, including earlier attempts. Each timing field is a space-separated series in nanoseconds ordered by pair. For each row, divide the median of `candidate_ns` by the median of `baseline_ns`, subtract one and multiply by 100. Count positions where the candidate exceeds the baseline to reproduce `slower_pairs`. The `control_ns` column contains a second baseline launch for phase probes only. The CSV applies the same rule to those probes for diagnosis, separately from the workflow warnings. The [original release comparison](measurements.md) retains its own samples and tables.

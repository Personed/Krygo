# Windows HTTP retest

The [original comparison](README.md) flagged session p95 with eight persistent clients. The [full follow-up](follow-up/README.md) measures the revised compiler on all three platforms. Lower times are better. Each persistent session includes connection setup and three validated replies.

## Changes and results

With eight clients the revised scheduler had a lower p95 in 59 of 72 pairs against 1.2.0. The median changes were -13.4% and -9.1%. Both runs used hosts with a 1.2.0 median above 3 ms. The result may differ on faster hosts. Compare versions within each run because the baseline varies between machines.

The first change (`795dcfe`) returned newly accepted plaintext sockets to the bounded queue when the request had not arrived. One of the two Windows runners still showed a slowdown at eight clients (+36.4% despite 4.5% less time per request).

The next revision (`cc324ff`) limited speculative accepts to one wave of workers. It gave a lone recent writer up to 100 µs to send another request. A new connection can briefly rejoin the queue for up to 2 ms without resetting its read deadline. This trades bounded polling for fewer switches between connections. The default serial listener remains unchanged.

A warning requires a median slowdown of at least 10% with at least 75% of pairs slower. Bold deltas in the balanced tables mark these warnings. The percentage in the last column compares total burst time divided by request count with the same measurement on 1.2.0.

## Balanced Windows runs

Each runner compiled v1.2.0, the previous PR head (`1052bb9`) and the indicated candidate. Both 1.3 servers used four I/O workers and 1,024 queue slots. Version 1.2 used its serial listener. The client started a fresh server outside the clock for every measurement. After six warmup rounds, each of the six launch orders ran six times at every client count. The tables show medians of per-burst p95 values. With eight clients p95 is the slowest session.

### [Run 1 · 795dcfe](https://github.com/Personed/Krygo/actions/runs/50962178929/artifacts/17506792048)

| Clients | 1.2.0 (ms) | Previous (ms) | Candidate (ms) | vs 1.2.0 | vs previous | Slower than 1.2.0 | Time/request |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 0.659 | 0.590 | 0.600 | -8.9% | +1.7% | 9/36 | -5.5% |
| 4 | 1.783 | 2.609 | 1.582 | -11.3% | -39.3% | 1/36 | -19.3% |
| 8 | 3.472 | 3.747 | 3.574 | +2.9% | -4.6% | 23/36 | -12.0% |
| 16 | 6.782 | 6.144 | 6.061 | -10.6% | -1.3% | 10/36 | -18.6% |
| 32 | 13.253 | 11.297 | 11.291 | -14.8% | -0.1% | 1/36 | -16.1% |

### [Run 2 · 795dcfe](https://github.com/Personed/Krygo/actions/runs/50962178929/artifacts/17507077001)

| Clients | 1.2.0 (ms) | Previous (ms) | Candidate (ms) | vs 1.2.0 | vs previous | Slower than 1.2.0 | Time/request |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 0.487 | 0.477 | 0.472 | -3.1% | -1.0% | 12/36 | -2.8% |
| 4 | 1.106 | 1.421 | 1.127 | +1.9% | -20.7% | 21/36 | -14.4% |
| 8 | 2.030 | 2.653 | 2.769 | **+36.4%** | +4.4% | 34/36 | -4.5% |
| 16 | 4.207 | 4.545 | 4.541 | +7.9% | -0.1% | 28/36 | -11.3% |
| 32 | 8.645 | 8.204 | 8.372 | -3.2% | +2.0% | 14/36 | -9.6% |

### [Run 3 · cc324ff](https://github.com/Personed/Krygo/actions/runs/50963634560/artifacts/17508025515)

| Clients | 1.2.0 (ms) | Previous (ms) | Candidate (ms) | vs 1.2.0 | vs previous | Slower than 1.2.0 | Time/request |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 0.759 | 0.690 | 0.670 | -11.7% | -2.9% | 8/36 | -9.6% |
| 4 | 1.849 | 2.602 | 1.724 | -6.7% | -33.8% | 7/36 | -18.3% |
| 8 | 3.420 | 3.736 | 2.962 | -13.4% | -20.7% | 1/36 | -10.0% |
| 16 | 6.918 | 6.288 | 5.892 | -14.8% | -6.3% | 2/36 | -12.8% |
| 32 | 13.526 | 11.491 | 11.301 | -16.4% | -1.7% | 1/36 | -9.0% |

### [Run 4 · cc324ff](https://github.com/Personed/Krygo/actions/runs/50963634560/artifacts/17508087795)

| Clients | 1.2.0 (ms) | Previous (ms) | Candidate (ms) | vs 1.2.0 | vs previous | Slower than 1.2.0 | Time/request |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 0.777 | 0.690 | 0.714 | -8.1% | +3.5% | 12/36 | -4.8% |
| 4 | 1.811 | 2.654 | 1.645 | -9.2% | -38.0% | 8/36 | -15.9% |
| 8 | 3.614 | 3.890 | 3.285 | -9.1% | -15.6% | 12/36 | -7.9% |
| 16 | 7.438 | 6.965 | 6.368 | -14.4% | -8.6% | 2/36 | -10.5% |
| 32 | 17.084 | 13.642 | 14.206 | -16.9% | +4.1% | 6/36 | -11.0% |

## Standard scale suite

This separate job compares the PR with v1.2.0. The table reports the initial four pairs in milliseconds. A median slowdown of at least 10% with at least 75% of pairs slower on either timed metric triggers 12 more pairs. The final column shows those p95 retests.

| Revision and runner | Clients | Initial p95 | Retest p95 |
| --- | ---: | ---: | ---: |
| [1052bb9 · Linux](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17502544869) | 1 | 0.320 → 0.276 (-13.9%) | — |
| [1052bb9 · Linux](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17502544869) | 8 | 1.501 → 1.153 (-23.2%) | — |
| [1052bb9 · Linux](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17502544869) | 32 | 5.364 → 3.553 (-33.8%) | — |
| [1052bb9 · Linux](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17502544869) | 128 | 21.808 → 12.986 (-40.5%) | — |
| [1052bb9 · Linux](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17502544869) | 512 | 1461.482 → 1250.812 (-14.4%) | — |
| [1052bb9 · Windows](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17503004859) | 1 | 0.691 → 0.605 (-12.5%) | — |
| [1052bb9 · Windows](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17503004859) | 8 | 2.631 → 3.051 (+16.0%) | 2.535 → 3.072 (+21.2%) |
| [1052bb9 · Windows](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17503004859) | 32 | 10.195 → 8.412 (-17.5%) | — |
| [1052bb9 · Windows](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17503004859) | 128 | 40.140 → 34.914 (-13.0%) | — |
| [1052bb9 · Windows](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17503004859) | 512 | 1283.809 → 1053.790 (-17.9%) | — |
| [1052bb9 · macOS](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17505200170) | 1 | 1.076 → 1.125 (+4.5%) | — |
| [1052bb9 · macOS](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17505200170) | 8 | 3.717 → 2.002 (-46.1%) | — |
| [1052bb9 · macOS](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17505200170) | 32 | 11.802 → 15.888 (+34.6%) | 14.656 → 6.263 (-57.3%) |
| [1052bb9 · macOS](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17505200170) | 128 | 47.668 → 13.416 (-71.9%) | — |
| [1052bb9 · macOS](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17505200170) | 512 | 225.955 → 119.222 (-47.2%) | — |
| [795dcfe · Linux](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507291221) | 1 | 0.253 → 0.218 (-13.9%) | — |
| [795dcfe · Linux](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507291221) | 8 | 1.068 → 0.847 (-20.7%) | — |
| [795dcfe · Linux](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507291221) | 32 | 3.833 → 2.655 (-30.7%) | — |
| [795dcfe · Linux](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507291221) | 128 | 14.943 → 10.071 (-32.6%) | — |
| [795dcfe · Linux](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507291221) | 512 | 1458.766 → 1255.524 (-13.9%) | — |
| [795dcfe · Windows](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507077451) | 1 | 0.444 → 0.409 (-7.8%) | — |
| [795dcfe · Windows](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507077451) | 8 | 1.721 → 2.043 (+18.7%) | — |
| [795dcfe · Windows](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507077451) | 32 | 5.960 → 5.403 (-9.3%) | — |
| [795dcfe · Windows](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507077451) | 128 | 23.608 → 26.452 (+12.0%) | 24.023 → 24.793 (+3.2%) |
| [795dcfe · Windows](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507077451) | 512 | 1027.896 → 1027.017 (-0.1%) | — |
| [795dcfe · macOS](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17505869655) | 1 | 1.042 → 1.099 (+5.4%) | — |
| [795dcfe · macOS](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17505869655) | 8 | 3.351 → 2.288 (-31.7%) | — |
| [795dcfe · macOS](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17505869655) | 32 | 7.685 → 4.009 (-47.8%) | — |
| [795dcfe · macOS](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17505869655) | 128 | 33.980 → 14.075 (-58.6%) | — |
| [795dcfe · macOS](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17505869655) | 512 | 124.680 → 70.167 (-43.7%) | — |
| [cc324ff · Linux](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508315309) | 1 | 0.281 → 0.262 (-6.9%) | — |
| [cc324ff · Linux](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508315309) | 8 | 1.180 → 0.690 (-41.5%) | — |
| [cc324ff · Linux](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508315309) | 32 | 4.469 → 2.185 (-51.1%) | — |
| [cc324ff · Linux](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508315309) | 128 | 15.611 → 8.765 (-43.9%) | — |
| [cc324ff · Linux](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508315309) | 512 | 1461.565 → 1267.402 (-13.3%) | — |
| [cc324ff · Windows](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508387281) | 1 | 0.747 → 0.685 (-8.3%) | — |
| [cc324ff · Windows](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508387281) | 8 | 3.463 → 2.881 (-16.8%) | — |
| [cc324ff · Windows](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508387281) | 32 | 13.582 → 11.936 (-12.1%) | — |
| [cc324ff · Windows](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508387281) | 128 | 53.650 → 53.905 (+0.5%) | — |
| [cc324ff · Windows](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508387281) | 512 | 1043.925 → 1039.736 (-0.4%) | — |
| [cc324ff · macOS](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508341710) | 1 | 0.541 → 0.712 (+31.5%) | 0.590 → 0.637 (+7.9%) |
| [cc324ff · macOS](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508341710) | 8 | 2.110 → 1.072 (-49.2%) | — |
| [cc324ff · macOS](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508341710) | 32 | 6.040 → 2.312 (-61.7%) | — |
| [cc324ff · macOS](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508341710) | 128 | 23.873 → 8.201 (-65.6%) | — |
| [cc324ff · macOS](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508341710) | 512 | 109.407 → 70.653 (-35.4%) | — |

## Windows streaming control

These 32 clients each read one response with 16 chunks. The table includes both timed metrics in milliseconds and all available retests.

| Revision | Metric | Initial | Retest |
| --- | --- | ---: | ---: |
| [1052bb9](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17503004859) | p95 | 7.191 → 8.332 (+15.9%) | 7.307 → 7.640 (+4.6%) |
| [1052bb9](https://github.com/Personed/Krygo/actions/runs/50955461074/artifacts/17503004859) | Time/request | 0.336 → 0.381 (+13.5%) | 0.342 → 0.358 (+4.6%) |
| [795dcfe](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507077451) | p95 | 4.331 → 5.695 (+31.5%) | 4.641 → 5.519 (+18.9%) |
| [795dcfe](https://github.com/Personed/Krygo/actions/runs/50962184243/artifacts/17507077451) | Time/request | 0.218 → 0.272 (+24.8%) | 0.233 → 0.268 (+15.1%) |
| [cc324ff](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508387281) | p95 | 9.447 → 9.784 (+3.6%) | — |
| [cc324ff](https://github.com/Personed/Krygo/actions/runs/50963642673/artifacts/17508387281) | Time/request | 0.476 → 0.495 (+4.0%) | — |

## Reproduction

Run `python -X utf8 benchmarks/results/v1.3.0/retest.py` to verify [the raw reports](http.zip) and rebuild these tables in memory. The ZIP preserves selected GitHub artifact members with their original line endings and includes a manifest with commit IDs and SHA-256 digests. The archive keeps both attempts even where Actions replaced an older artifact.

To measure new builds, follow the [scale setup](../../scale.md) and run `python -X utf8 benchmarks/persistent.py STABLE PREVIOUS CANDIDATE persistent.json` with the three release-mode compiler paths in that order.

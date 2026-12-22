# Local HTTP handler diagnostic (Linux)

The isolated handler optimization skips deadline setup for callbacks without the Clock effect. The compiler was built from the previous PR head with only the HTTP handler change; this test is not the combined candidate or Windows evidence. v1.2.0 is the stable reference.

The test used the existing `benchmarks/api/phases.py` runner, with 18 balanced rounds of 200 fresh connections to Vértice /health. The control runs the exact v1.2.0 binary in a separate process. Other tasks were active on the shared machine.

| Variant | Median wall (ms) | Median p95 (ms) |
| --- | ---: | ---: |
| v1.2.0 | 48.334 | 0.282 |
| Isolated HTTP change | 48.197 | 0.278 |
| Identical v1.2.0 control | 58.350 | 0.274 |

The candidate wall time changed by -0.28%; the unchanged baseline control changed by +20.72%. This variation means these Linux timings do not establish a Windows latency improvement.

Original samples are in [samples.zip](samples.zip) with [SHA-256 member digests](digests.json). Extract them into a directory and run `python benchmarks/api/phases.py --summarize DIRECTORY` to validate the order, payload metadata and same-binary control.

Local Rust V04 and stdlib13 tests and HTTP server, pool, cancellation, drain, stream and replay integration tests passed. Local dev-only dependencies were resolved from the offline cache without changing the repository lockfile. CI uses the exact lockfile.

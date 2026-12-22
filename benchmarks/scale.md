# Paired scale tests

Build the two compiler revisions in release mode with the same Rust toolchain. Use Python 3.12 with psutil 7.1.3, OpenSSL, a C compiler and an installed Rust toolchain with access to the pinned TLS dependencies. Run from the candidate checkout.

```sh
python -X utf8 benchmarks/scale.py ../baseline/target/release/krygo target/release/krygo target/scenarios/scale.json
```

Append `.exe` to both paths on Windows. Add `--only projects`, `--only runtime`, `--only replay` or `--only http` to isolate a group. In CI the base is the PR comparison revision. Each pair runs both compilers on the same runner. The starting order reverses each round. Two warmup pairs are discarded. A median slowdown of at least 10% with at least 75% of pairs slower triggers 12 additional pairs for that workload. Both series remain in the report.

- Projects contain exactly 10,000 or 50,000 functions across 49 modules. Time six pairs each for fresh checks, warm checks and a single edited body. Compare all files in each cache. The persistent compiler runs separately for 12 measured edits after two warmups. Its response must confirm that exactly one body was checked.
- The C11 case reads 10,000,000 bytes of valid UTF-8 plus a newline, trims whitespace and checks scalar length. The native case appends 30,000 names and scores and checks a Python reference sum. The native target may select different code generation paths in different releases.
- Validate and replay 100,000 and 1,000,000 output events with four pairs. The C11 programs use replay support. Check every output byte and the final event count.
- Persistent HTTP uses 1, 8, 32, 128 and 512 concurrent client coroutines with three serial requests each. The client checks each response before sending the next request on that connection. The p95 spans connection establishment through the final response per session. Throughput is one billion divided by wall nanoseconds per request. Each burst starts a fresh server outside the timing window. Four workers and a queue of 1,024 are enabled only on the candidate. The earlier release uses its serial listener. For default settings see the separate Vértice API suite.
- A second client arrives while the first connection is kept idle for 250 ms. Other trials validate 16 chunks per stream at 32 clients and two authenticated requests per TLS 1.3 connection at eight clients. The temporary certificate must validate for localhost, and requests using a wrong token must fail. The common handler uses a fixed synthetic credential on both releases.
- The sustained test samples server RSS every 1,024 requests through 9,216 requests. An increase over 8 MiB from first to last sample with growth in at least six of eight intervals raises a warning. This screen cannot rule out slower leaks. RSS includes threads and the system allocator. C11 heap diagnostics are measured separately.
- The six C11 host workloads run again with memory and collector diagnostics on each system. Check the reference output, the combined 128 KiB cache bound and zero live or cached bytes at exit. Collection times depend on the C clock resolution. Linux also counts allocator calls using linker wrappers in the original host comparison.

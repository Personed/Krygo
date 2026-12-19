# Compiler comparisons

Run both workloads on one Linux x86-64 host with stable Rust, Go, Python 3.12, Node.js, GCC and G++. The harness uses only local tools.

```sh
cargo build --release --locked
python3 benchmarks/run.py --samples 7
```

The report and individual samples are written to `target/benchmarks/summary.md` and `target/benchmarks/samples.json`. Each [Compiler run](https://github.com/Personed/Krygo/actions/workflows/ci.yml) also publishes them in `krygo-benchmarks-linux-x64`.

| Case | Computation | Required stdout |
| --- | --- | --- |
| [race](race) | Update a bounded integer and accumulate points over 2,000,000 rounds | `3499903` |
| [fib](fib) | Recursive Fibonacci at 31, without memoization | `1346269` |

Each workload runs with four Krygo configurations (`native` direct ELF, `host` via C11, `wasm` and `rust`), Rust, C++, Go and Python. A wrong result or failed command stops the run. No timing threshold gates a build.

## How to read the numbers

- Build time is the median wall time of three fresh outputs after one warm-up build. It includes the compiler process. Global toolchain caches such as Go's standard library may be warm. The optional Krygo incremental cache is disabled.
- Execution time starts before creating a child process and ends when that process exits. The [measurement helper](measure.c) uses the monotonic clock. Runs rotate the starting implementation and discard the first complete pass.
- Peak resident memory is the median `wait4` high-water mark for each program. A zero reading is reported as unavailable. The output size counts only the generated file.
- Wasm runs include Node startup, module validation, compilation and execution. Python runs source with bytecode caching disabled. Neither runtime is included in an output size. The Rust backend includes Krygo runtime initialization. The direct ELF includes a small output routine.
- The [runner](run.py) records tool versions and uses optimized builds. The inputs keep arithmetic in range. Krygo checks signed overflow on every backend. Compiler optimizations, process startup, scheduling and host architecture all influence results.

These workloads measure scalar control flow and calls. They cannot predict throughput for HTTP, persistence, collections or the Vértice service.

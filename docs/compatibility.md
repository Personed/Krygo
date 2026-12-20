# Moving from Krygo 0.9.2 to 1.0

Krygo 1.0 keeps the 0.9.2 source language, project files, effect checks and `krygo-trace 1` format. Rebuild existing programs to get the new code generation. You can keep your `.kg` sources, `krygo.toml`, `krygo.lock` and recorded traces. Your own package version is independent of the compiler version.

For a 1.0.0 project, install 1.0.1 and rebuild. The patch keeps the same source, lockfile and recording formats. It can skip allocating an intermediate list or looking up the current map key again when the compiler can prove the result is unchanged.

## Check an existing application

Install the [1.0.1 compiler](https://github.com/Personed/Krygo/releases/tag/v1.0.1) for Linux x86-64, Windows x86-64 or macOS ARM64. Confirm the version, check the package and run its tests. From a project that has an entry point and tests, run

```sh
krygo --version
krygo check
krygo test
krygo build -o app-1
```

Use a new filename, such as `app-1.exe` on Windows. Krygo refuses to overwrite an existing file. If the project uses remote packages, restore any missing cached sources with `krygo fetch --locked`. The incremental cache can be recreated. Cache contents and generated binary layout are implementation details.

For a program built with the default Rust backend, replay a successful recording from the previous build before switching over.

```sh
./app-1 --replay session.ktr
```

On Windows run `.\app-1.exe --replay session.ktr`. Pass only the trace. Replay reads saved inputs and checks the order and values of effects, including the final event. A change in those observations still causes a mismatch. See the [trace format and privacy guidance](replay.md) before sharing a recording.

## What the comparison covers

- The [language](language.md) retains checked integer arithmetic, explicit effects, eager fallback evaluation, ordered iteration and value semantics for collections. The optimizer can share a map lookup only when both keys are the same binding or literal.
- The default backend can inline a bounded number of recursive calls. It still evaluates every argument and operation. It does not memoize results. Plain optimized Rust builds use `-C opt-level=2` and `-C panic=abort`. An unexpected internal Rust panic aborts that executable. Checked arithmetic and assertion failures keep their diagnostics and exit status. TLS builds use the separate Cargo profile.
- The [backend support table](backends.md) still applies. Record and replay require the Rust backend. Direct encoders cover scalar programs. The host backend uses C11. The compiler's Rust internals, generated Rust and C sources and cache keys are outside the source and trace compatibility checks.
- The release tests compare the same 8,192 events in both directions on all three platforms. They check identical output, rejection of five malformed logs and validation of file, origin and TLS options. The [paired benchmarks](../benchmarks/results/v1.0.1/README.md) include the Vértice terminal, with 720 races verified against a fixed transcript.

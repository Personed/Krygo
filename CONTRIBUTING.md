# Working on Krygo

Run from the repository root with Rust, Cargo, rustfmt, Clippy, curl, Python 3.12, Node.js 22, Git, a host linker and GCC or Clang available. On Windows use MinGW-w64 GCC. The HTTPS test uses OpenSSL to generate a temporary certificate and requires a C toolchain. HTTP tests use a loopback server.

```sh
cargo fmt --check
rustfmt --edition 2021 --check src/runtime.rs src/runtime/files.rs src/runtime/http.rs src/runtime/json.rs src/runtime/stdlib.rs src/runtime/tasks.rs src/runtime/server.rs src/runtime/tls.rs src/runtime/transport.rs
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
cargo run --locked -- fmt --check examples
cargo run --locked -- test examples/tasks.kg
cargo run --locked -- test examples/batch.kg
cargo run --locked -- test examples/vertice/api.kg
python3 tests/direct.py
python3 tests/host.py
target/release/krygo test tests/host_collections.kg --target rust
python3 tests/host_text.py
python3 tests/git_packages.py
python3 tests/server.py
python3 tests/batch.py
python3 tests/tls.py
python3 scripts/distribute.py
node --test editors/vscode/test/core.test.js
cargo run --locked -- test examples/collections.kg
cargo run --locked -- test examples/vertice/main.kg
cargo run --locked -- test examples/data.kg
cargo run --locked -- test examples/vertice
```

Cache the locked RustCrypto `sha2` dependencies with `cargo fetch --locked` before building offline. The Mach-O writer uses SHA-256 to sign executable pages. The optional TLS application has its own manifest template and lock under `support/tls`. Cache those crates before running the HTTPS test offline.

The direct tests use Node.js and, on Linux x86-64, `cc` and `ar`. The [comparison suite](benchmarks/README.md) also needs Linux x86-64, Go, G++, a JDK and `kotlinc`. Run `python3 -m unittest discover -s benchmarks` and `python3 benchmarks/run.py --check-only` to verify the programs. Omit `--check-only` to collect timings and raw samples for review.

## Compiler map

| File | Responsibility |
| --- | --- |
| [lex.rs](src/lex.rs) | Tokenize source and track positions |
| [parse.rs](src/parse.rs) | Parse declarations, blocks and expressions by precedence |
| [ast.rs](src/ast.rs) | Define the syntax tree |
| [project.rs](src/project.rs) | Resolve module paths, visibility, namespaces and dependency cycles |
| [recheck.rs](src/recheck.rs) | Validate successful check records, compare declaration digests and select bodies to check |
| [format.rs](src/format.rs) | Format source using parser roles and lexer comments |
| [callbacks.rs](src/check/callbacks.rs) | Type-check task and HTTP handler boundaries |
| [packages.rs](src/packages.rs) | Resolve Git sources, caches and locks |
| [resolve.rs](src/packages/resolve.rs) | Traverse manifests and validate transitive package sources |
| [definition.rs](src/definition.rs) | Locate lexical bindings and imported definitions for the editor |
| [manifest.rs](src/manifest.rs) | Read project metadata and edit local dependencies in the CLI |
| [stdlib.rs](src/stdlib.rs) | Define standard library signatures, effects and native symbols |
| [runtime/](src/runtime/) | Implement standard functions in the generated application |
| [check.rs](src/check.rs) | Validate declarations, effects, lexical scopes and control flow |
| [types.rs](src/check/types.rs) | Collect signatures, resolve type parameters and validate layouts |
| [expression.rs](src/check/expression.rs) | Give each expression a checked type |
| [calls.rs](src/check/calls.rs) | Infer generics and validate constructors, built-ins and calls |
| [patterns.rs](src/check/patterns.rs) | Check coverage, scope and arm results |
| [ir.rs](src/ir.rs) | Represent checked modules independently of Rust |
| [host.rs](src/backend/host.rs) | Sequence typed expressions and generate C11 with explicit root slots |
| [host/](src/backend/host/) | Implement managed values, text, file grants and JSON in the host executable |
| [opt.rs](src/backend/opt.rs) | Fold scalar constants, simplify branches and estimate read frequency |
| [lower.rs](src/backend/lower.rs) | Map checked scalar expressions to slots, calls and structured control flow |
| [x86.rs](src/backend/x86.rs) and [elf.rs](src/backend/elf.rs) | Encode x86-64 routines, relocations, executables and object files |
| [windows.rs](src/backend/x86/windows.rs) | Link PE32+ images and bridge Win64 console calls |
| [arm64.rs](src/backend/arm64.rs) and [macho.rs](src/backend/macho.rs) | Encode Apple silicon instructions, link and ad hoc sign Mach-O images |
| [wasm.rs](src/backend/wasm.rs) | Write Wasm sections and instructions directly |
| [incremental.rs](src/incremental.rs) | Check and persist function code for an explicit cache directory |
| [direct.rs](src/direct.rs) | Select targets, link C inputs and run direct programs |
| [emit.rs](src/emit.rs) | Lower the typed program to Rust source |
| [lists.rs](src/emit/lists.rs) | Prove that append-only integer lists need only their last value and identify bounded range appends and borrowed reads |
| [fusion.rs](src/emit/fusion.rs) | Combine list updates with reductions and reuse current map entries while preserving error order |
| [embedded.rs](src/embedded.rs) | Expand embedded source fragments verified at build time by [build.rs](build.rs) |
| [runtime.rs](src/runtime.rs) | Implement checked operations and the trace protocol in generated programs |
| [main.rs](src/main.rs) | Drive the CLI, backend, temporary directory and executable installation |

The public `krygo::compile` function takes source text and a `Target`. For multiple modules, use `compile_project` with a root name, source, target and a logical-path loader. Use `compile_package` to supply local package aliases. Check mode returns an empty string after validation and skips the emitter. Application and test modes return Rust source. Use `compile_binary` with a `Backend` and a `CodeCache` implementation (or `&mut ()` to disable caching) to generate direct targets. Use `compile_native` to receive an ELF, PE or Mach-O executable or C11 source after one validation pass. The CLI owns external processes and file I/O.

Add a positive case and a diagnostic case in [compiler tests](tests/compiler.rs), [0.2 diagnostics](tests/v02.rs) or [0.3 diagnostics](tests/v03.rs) for syntax or type-system changes. Cover observable behavior in [CLI tests](tests/cli.rs). The build script packs runtime text and checks every fragment against its source. Format the embedded Rust files separately. Keep all source strings escaped at the backend boundary. For changes to the runtime protocol, test recording, successful replay, an intentional mismatch and truncated input.

Use synthetic data in tests and examples. Recordings and local executables belong outside Git.

The [championship regression test](tests/championship.rs) drives both Rust and native Vértice executables through the same 180 reproducible seasons. It checks the payout and all eight standings rows after each of 720 rounds. Run it separately with `cargo test --locked --test championship`.

## Publishing a release

Keep the Cargo package and lockfile, example manifests, VS Code extension and download links in sync. Put the new version first in [the changelog](CHANGELOG.md). A push to `main` in `Personed/Krygo` with the exact commit subject `Release Krygo vX.Y.Z` requests a stable release. Reserve that subject for publication.

The [Compiler workflow](.github/workflows/ci.yml) waits for the three operating systems, benchmarks and VS Code. It [packages the tested files](scripts/release.py), verifies the commit, versions and compiler checksums, then creates the tag and GitHub release. It refuses to reuse a tag. After publication, download the assets and check them against `SHA256SUMS`.

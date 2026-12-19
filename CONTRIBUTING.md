# Working on Krygo

Run from the repository root with Rust, Cargo, rustfmt, Clippy and a host linker available.

```sh
cargo fmt --check
rustfmt --edition 2021 --check src/runtime.rs
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
cargo run --locked -- test examples/collections.kg
cargo run --locked -- test examples/vertice/main.kg
```

The compiler has no third-party crate dependencies. After installing the toolchain you can run Cargo offline.

## Compiler map

| File | Responsibility |
| --- | --- |
| [lex.rs](src/lex.rs) | Tokenize source and track positions |
| [parse.rs](src/parse.rs) | Parse declarations, blocks and expressions by precedence |
| [ast.rs](src/ast.rs) | Define the syntax tree |
| [project.rs](src/project.rs) | Resolve sibling imports, visibility and dependency cycles |
| [check.rs](src/check.rs) | Validate declarations, effects, lexical scopes and control flow |
| [types.rs](src/check/types.rs) | Collect signatures, resolve type parameters and validate layouts |
| [expression.rs](src/check/expression.rs) | Give each expression a checked type |
| [calls.rs](src/check/calls.rs) | Infer generics and validate constructors, built-ins and calls |
| [patterns.rs](src/check/patterns.rs) | Check coverage, scope and arm results |
| [ir.rs](src/ir.rs) | Represent checked modules independently of Rust |
| [emit.rs](src/emit.rs) | Lower the typed program to Rust source |
| [runtime.rs](src/runtime.rs) | Implement checked operations and the trace protocol in generated programs |
| [main.rs](src/main.rs) | Drive the CLI, backend, temporary directory and executable installation |

The public `krygo::compile` function takes source text and a `Target`. For multiple modules, use `compile_project` with a root name, source, target and a sibling-source loader. Check mode returns an empty string after validation and skips the emitter. Application and test modes return Rust source. The CLI is responsible for invoking `rustc`.

Add a positive case and a diagnostic case in [compiler tests](tests/compiler.rs) or [0.2 diagnostics](tests/v02.rs) for syntax or type-system changes. Cover observable behavior in [CLI tests](tests/cli.rs). The runtime is embedded as text, so format it separately. Keep all source strings escaped at the backend boundary. For changes to the runtime protocol, test recording, successful replay, an intentional mismatch and truncated input.

Use synthetic data in tests and examples. Recordings and local executables belong outside Git.

The [championship regression test](tests/championship.rs) drives the native Vértice program through 180 reproducible seasons. It checks the payout and all eight standings rows after each of 720 rounds. Run it separately with `cargo test --locked --test championship`.

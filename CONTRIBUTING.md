# Working on Krygo

Run from the repository root with Rust, Cargo, rustfmt, Clippy and a host linker available.

```sh
cargo fmt --check
rustfmt --edition 2021 --check src/runtime.rs
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
cargo run --locked -- test examples/podium.kg
```

The compiler has no third-party crate dependencies. After installing the toolchain you can run Cargo offline.

## Compiler map

| File | Responsibility |
| --- | --- |
| [lex.rs](src/lex.rs) | Tokenize source and track positions |
| [parse.rs](src/parse.rs) | Parse declarations, blocks and expressions by precedence |
| [ast.rs](src/ast.rs) | Define the syntax tree |
| [check.rs](src/check.rs) | Validate declarations, effects, lexical scopes and control flow |
| [expression.rs](src/check/expression.rs) | Type expressions and lower checked operations to Rust |
| [runtime.rs](src/runtime.rs) | Implement checked operations and the trace protocol in generated programs |
| [main.rs](src/main.rs) | Drive the CLI, backend, temporary directory and executable installation |

The public `krygo::compile` function takes source text and a `Target`. Check mode returns an empty string after validation. Application and test modes return Rust source. The CLI is responsible for invoking `rustc`.

Add a positive case and a diagnostic case in [compiler tests](tests/compiler.rs) for syntax or type-system changes. Cover observable behavior in [CLI tests](tests/cli.rs). The runtime is embedded as text, so format it separately. Keep all source strings escaped at the backend boundary. For changes to the runtime protocol, test recording, successful replay, an intentional mismatch and truncated input.

Use synthetic data in tests and examples. Recordings and local executables belong outside Git.

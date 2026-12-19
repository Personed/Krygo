# Roadmap

Krygo aims to make a small script grow into a maintainable application. The deciding tests for a feature are how clearly it reads, whether its effects stay visible and how it behaves under replay. The milestones below are design goals, with no release dates assigned.

## Today · 0.1.0-alpha.1

Single-file native programs, checked types and effects, value records, assertions, pure tests and sequential replay for the console and clock. The reference compiler is written in Rust and invokes Rust's native backend through generated Rust source.

## Next · Useful data

- Introduce lists, iteration and safe indexing. Use a missing-result type for failed lookups.
- Add enums with exhaustive matching, then model recoverable failures with `Result`.
- Add a module system with explicit exports, cycle diagnostics and project tests.
- Demonstrate this stage with a small standings calculator that handles malformed results.

## Tooling and interoperability

- Separate type checking from emission with a typed intermediate representation.
- Add a formatter, machine-readable diagnostics and editor integration.
- Define bounded file access and recordable file reads. Test that replays never repeat external writes.
- Design a versioned C calling convention and a WebAssembly target. Track compiler time, binary size and application memory on reproducible benchmarks before changing the backend.

## Research

- Evaluate structured concurrency with explicit sharing rules and a recorded task schedule.
- Explore replay checkpoints, trace redaction and source-level debugging.
- Try the same core library in a command-line tool, a service and a game simulation. Use the results to guide standard library and UI work.

A new effect needs a clear signature, well-defined failure behavior, a replay strategy and tests for accidental access. Features in these sections are proposals until they have working examples and passing tests.

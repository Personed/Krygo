# Krygo

**A native language for programs you can replay.**

[Get started](#get-started) · [Language guide](docs/language.md) · [Vértice](examples/vertice/README.md) · [Replay](docs/replay.md) · [Roadmap](docs/roadmap.md) · [Português](docs/pt-BR.md)

Krygo is an experimental, statically typed programming language. Functions declare their access to the console and the clock. Record a run once, change the code, and replay it to find the first event that changed.

```rust
fn greeting(name: String) -> String {
    return "Welcome, {name}!"
}

fn main() uses Console, Clock {
    print("Driver name?")
    let name = input()
    let timestamp = now_ms()
    print(greeting(name))
    print("Registered at {timestamp}")
}

test "names keep their accents" {
    assert_eq(greeting("João"), "Welcome, João!")
}
```

This is [a complete program](examples/session.kg). The greeting has no external effects. The compiler checks that every caller of an effectful function declares the effects it uses, including indirect calls.

## New in 0.2.0

[Typed collections and generics](docs/collections.md) make it possible to model real data. A checked lookup returns an option, and the compiler requires a match to cover every case.

```rust
fn first<T>(items: List<T>) -> Option<T> {
    return items[0]
}

fn main() uses Console {
    let podium = ["Maya", "Alex", "João"]
    match first(podium) {
        Some(name) => { print("Winner: {name}") }
        None => { print("No finishers") }
    }
}
```

Try [the collection example](examples/collections.kg) for records, ordered maps, enum payloads and recoverable errors. See the [changelog](CHANGELOG.md) for migration notes.

## Get started

Krygo needs Rust 1.80 or later, Cargo and a native linker. The compiler and generated programs use only the Rust standard library. From the repository root, run

```sh
cargo install --path . --locked --offline
krygo run examples/hello.kg
krygo test examples/collections.kg
```

To try it without installing, use `cargo run --locked -- run examples/hello.kg`. Keep `rustc` on your path for native compilation.

### Run the Vértice championship

The [Vértice project](examples/vertice/README.md) calculates eight-driver standings, prevents duplicate rewards and saves an event journal. Its four Krygo modules cover three calendars. Run the sample season from the repository root in a POSIX shell.

```sh
krygo test examples/vertice/main.kg
krygo run examples/vertice/main.kg --record cup.ktr < examples/vertice/season.txt
krygo replay examples/vertice/main.kg cup.ktr
```

The sample player finishes first, second and first. The final table awards 68 points and 13,350 credits. See [the Portuguese guide](examples/vertice/README.md) for PowerShell instructions, interactive commands and resuming a season.

### Catch a regression

```sh
krygo run examples/session.kg --record first.ktr
krygo replay examples/session.kg first.ktr
```

Enter a name on the first run. Replay uses the saved name and clock reading. Change `Welcome` in the greeting to `Hello` and run the replay again. The command exits with an output mismatch at event 4, even if the timestamps on your machine have changed.

**Recordings contain the input and output in full.** Use sample data and keep the files private. A recording always needs a fresh filename.

### Start a project

```sh
krygo new hello
cd hello
krygo check
krygo test
krygo build
```

Run the resulting program with `./main` on Linux or macOS, or `.\main.exe` on Windows. The executable runs independently of the compiler on a compatible host.

| Command | What it does |
| --- | --- |
| `krygo new DIR` | Creates a directory, a main function and a test |
| `krygo check [FILE]` | Checks the root and its imported modules without invoking the backend |
| `krygo run [FILE] [--record LOG]` | Compiles and runs the program |
| `krygo replay FILE LOG` | Replays inputs and checks outputs in order |
| `krygo test [FILE]` | Runs the project's pure tests, stopping on the first failure |
| `krygo build [FILE] [-o PATH]` | Creates an optimized executable at a new path |

Omit `FILE` to use `main.kg` where shown. Build defaults to the file stem in your working directory. Choose a fresh output name to keep an older build.

## What works today

| Example | Language features |
| --- | --- |
| [Hello](examples/hello.kg) | Local type inference and string interpolation |
| [Podium](examples/podium.kg) | Value records, conditional returns and tests |
| [Fibonacci](examples/fibonacci.kg) | Mutable locals, range loops and checked arithmetic |
| [Session](examples/session.kg) | Console input, time and replay |
| [Collections](examples/collections.kg) | Arrays, lists, maps, generic records and exhaustive matching |
| [Vértice](examples/vertice/main.kg) | Multi-file programs, imports, error propagation and project tests |

The bootstrap compiler has its own lexer, parser, type checker and effect checker. It produces a [typed intermediate representation](src/ir.rs). A separate [emitter](src/emit.rs) lowers it to Rust. The CLI invokes `rustc` for native code generation. The [runtime](src/runtime.rs) is embedded in the generated program.

**0.2.0** supports local sibling modules and sequential execution. Package management, concurrency and a source-level debugger remain on the [roadmap](docs/roadmap.md). Syntax and trace formats can change before 1.0.

## Contributing

See [the development guide](CONTRIBUTING.md) for the compiler layout and checks. The name combines **K**otlin, **R**ust, P**y**thon and **Go**.

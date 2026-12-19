# Choosing a compiler backend

All targets use the same parser, project loader, type checker and effect checker. The Rust backend remains the default for programs such as the complete Vértice API. The two direct encoders let a prebuilt Krygo compiler generate scalar programs without starting Rust, an assembler or a linker.

| CLI option | Output | Requirements |
| --- | --- | --- |
| `--target rust` | Host executable | `rustc` and a native linker. [HTTPS](server.md#https) also uses Cargo and a C toolchain. |
| `--target native` | Linux x86-64 ELF, default `NAME.elf` | Any compiler host can emit the file. Execution requires Linux x86-64. |
| `--target wasm` | WebAssembly module, default `NAME.wasm` | Any compiler host can emit the file. `run` and `test` use Node.js. |
| `--target object` | Relocatable Linux x86-64 object, default `NAME.o` | Build only. Use a C linker to combine it with other objects. |

Build commands require a fresh output path. Run and test use temporary directories. In VS Code, choose `krygo.target` for Run, Test and Build. The editor's live diagnostics use the target-independent `check` command.

## A first program

From the repository root on Linux x86-64, run these commands.

```sh
krygo build examples/native/main.kg --target native -o season
./season
krygo test examples/native/main.kg --target native
krygo run examples/fibonacci.kg --target native
```

The [season example](../examples/native/main.kg) imports [a scoring library](../examples/native/cup.kg) and prints `Vértice · 68 points`. Run the same source with `krygo run examples/native/main.kg --target wasm` on Windows, macOS or Linux.

## Direct language subset

- `Int` is signed 64-bit. Both encoders check overflow in addition, subtraction, multiplication, division, remainder and negation. Division truncates toward zero. Division by zero, `MIN / -1` and `MIN % -1` trap.
- `Bool` supports comparisons, `!`, short-circuit `&&` and `||`, and boolean `match`. Functions can return `Int`, `Bool` or `Unit`. Direct x86-64 calls have up to six parameters.
- Local `let` and `var` bindings, reassignment, lexical shadowing, recursion, `if`, `while`, half-open integer ranges, module imports and tests are available.
- Console output supports integers, booleans, literal text, immutable literal bindings and interpolation of these values. Typed `assert` and scalar `assert_eq` work in tests and programs.
- Use the default backend for floats, general string operations, records, collections, generics, input, files, networking, threads, clocks, TLS or record/replay. All function definitions in imported modules must fit the selected backend. Unsupported constructs produce `E101`. `check` alone only validates language rules.

The direct native runtime writes to standard output with Linux system calls and reports arithmetic and assertion failures to standard error before exiting with status 1. Wasm failures trap. A direct executable has no runtime flag parser.

## WebAssembly

A library exports public functions declared in its root module. Private functions and imported helpers stay internal. Applications export `main`, which the host invokes explicitly. Numeric values cross the boundary as `i64`, represented by JavaScript `BigInt`. Boolean inputs treat zero as false and other values as true. Outputs use `0n` and `1n`.

```sh
krygo build examples/native/cup.kg --target wasm
node examples/native/host.mjs cup.wasm
krygo test examples/fibonacci.kg --target wasm
```

Pure libraries like `cup.wasm` have no imports. A browser can instantiate the same file after it is served over HTTP.

```js
const response = await fetch("./cup.wasm")
const { instance } = await WebAssembly.instantiate(await response.arrayBuffer())
console.log(instance.exports.cup_total(1n, 2n, 1n))
```

Console modules use [a small host interface](../support/wasm/run.cjs). `krygo.write(offset: i32, length: i32)` reads a UTF-8 span from the exported `memory`. `krygo.integer(value: i64)` writes one decimal number. The module emits its own newlines. Each import is present only when needed. The console ABI is specific to Krygo and does not require WASI.

## Calling C and exporting Krygo

The initial ABI uses the Linux x86-64 System V calling convention. Public object functions and C declarations accept zero through six `Int` parameters and return `Int` or `Unit`. These map to `int64_t` and `void`. Use unique C-compatible names. Pointers, strings, variadic calls, aggregates and callbacks through function pointers are outside this ABI.

### Call Krygo from C

```sh
krygo build examples/native/cup.kg --target object --header cup.h -o cup.o
cc -I. examples/native/host.c cup.o -o host
./host
```

The [C host](../examples/native/host.c) includes the generated declarations and checks the 68-point result. Only public root functions and the optional application entry are visible to the linker. The header can also be included from C++.

### Call C from Krygo

```rust
extern "C" fn award(points: Int, multiplier: Int) -> Int uses Foreign

fn main() uses Console, Foreign {
    print(award(68, 100))
}
```

Build the [C implementation](../examples/native/award.c) and link the [Krygo caller](../examples/native/foreign.kg).

```sh
cc -c examples/native/award.c -o award.o
krygo run examples/native/foreign.kg --target native --link award.o
```

`--link` accepts explicit local `.o` and `.a` files, in argument order. It invokes `CC` or `cc` only on Linux x86-64. No library is fetched or linked from package metadata. A foreign declaration has no Krygo body and must declare exactly `uses Foreign`. Callers propagate the effect. Pure tests cannot call it. Invalid declarations or targets report `E100`.

**Link only trusted code.** The compiler checks the Krygo declaration. The developer must match the real C signature. Native code runs with process privileges outside Krygo's runtime grants and replay system. A trap in an exported Krygo routine terminates the hosting process.

## Incremental compilation

```sh
krygo build examples/native/main.kg --target native --incremental .krygo/code -o first
krygo build examples/native/main.kg --target native --incremental .krygo/code -o second
```

The second build reports reused and compiled functions on stderr. Try editing the point values in `cup.kg` before building to a third filename. The compiler validates the complete module graph on every invocation, reuses unchanged function bodies and rebuilds the final layout, data, relocations and exports. Changed indices or data offsets can require additional recompilation. A cache entry is checked against the complete lowered function key. Truncated or damaged entries are rebuilt.

The default backend forwards `--incremental DIR` to Rust's incremental compiler. It does not report the direct encoder's counters. TLS builds use a separate Cargo environment and reject this option. Use a private, trusted local cache directory. Keep it out of version control. Removing the directory between builds simply starts a fresh cache.

The [benchmark suite](../benchmarks/README.md) measures builds without this option so full compilation times are comparable.

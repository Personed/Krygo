# Choosing a compiler backend

All targets use the same parser, project loader, type checker and effect checker. The Rust backend remains the default for programs such as the complete Vértice API. The direct encoders let a prebuilt Krygo compiler generate programs with arithmetic, dynamic text and collections without starting Rust, an assembler or a linker.

| CLI option | Output | Requirements |
| --- | --- | --- |
| `--target rust` | Host executable | `rustc` and a native linker. [HTTPS](server.md#https) also uses Cargo and a C toolchain. |
| `--target native` | Local executable | Direct local encoder when eligible, otherwise the host toolchain |
| `--target host` | Windows PE (`NAME.exe`), macOS Mach-O (`NAME`) or Linux ELF (`NAME.elf`) | MinGW-w64 GCC on Windows, GCC or Clang on Unix |
| `--target elf` | Linux x86-64 ELF, default `NAME.elf` | Any compiler host can emit the file. Execution requires Linux x86-64. |
| `--target wasm` | WebAssembly module, default `NAME.wasm` | Any compiler host can emit the file. `run` and `test` use Node.js. |
| `--target pe` | Windows x86-64 PE32+, default `NAME.exe` | Build on any host. Run on Windows x86-64. |
| `--target macho` | macOS ARM64 Mach-O, default `NAME.macho` | Build on any host. Run on Apple silicon with macOS 11 or later. |
| `--target object` | Relocatable Linux x86-64 object, default `NAME.o` | Build only. Use a C linker to combine it with other objects. |

Build commands require a fresh output path. Run and test use temporary directories. In VS Code, choose `krygo.target` for Run, Test and Build. The editor's live diagnostics use the target-independent `check` command.

## Native applications

`native` chooses a generator after checking the whole project. Without file grants it tries direct ELF on Linux x86-64, PE on Windows x86-64 or Mach-O on macOS ARM64. Only a backend limitation (`E101`) triggers a retry using C11. Other architectures and builds with file grants start with C11. An explicit `--link` keeps the Linux object and linker path. Use `--target host` for a C11 build on any release platform.

`host` lowers checked Krygo to a single temporary C11 translation unit. It invokes `gcc` on Windows or `cc` on Unix. Set `CC` to a trusted GCC or Clang driver path without shell arguments. Build uses `-O2` and run/test use `-O1`. The driver receives `-pipe` to pass intermediate assembly through a pipe where supported. The emitter includes text helpers only when required and selects floating-point support separately. Scalar-only applications can omit the final heap traversal. For optimized executables, the linker strips symbols on Linux and Windows (`-s`) and local symbols on macOS (`-Wl,-x`). Run and test retain the usual linker defaults. Generate each binary on its target system. Only the building machine needs the compiler toolchain. A local executable still depends on the target's system libraries.

```sh
krygo test examples/collections.kg --target host
krygo run examples/data.kg --target native
krygo test examples/vertice --target native
krygo build examples/vertice --target native -o vertice
mkdir profiles
./vertice --allow-read profiles --allow-write profiles < examples/vertice/season.txt
```

See the [Vértice guide](../examples/vertice/README.md) for Windows, migration and restoration. For standalone C11 recording, add `--with-replay` to `build --target host` or `build --target native`. The CLI enables it automatically for `run --record` and `replay`. The host runtime implements `Console`, `Clock`, `FileRead` and `FileWrite`, plus `std::math`, `std::text` and `std::json`. File access is denied until the user grants directories at execution. Reads and writes accept relative regular files under those directories. The runtime rejects links and traversal, caps each file at 1 MiB, and stages replacements before renaming them. Use a user-controlled directory free of concurrent untrusted modifications. These checks operate within the application. Use OS isolation when running untrusted code.

Float operations use binary64, including IEEE comparisons. Formatting uses the C library's round-trip conversion and can differ from Rust for ties. Unicode case mapping uses the compiler's per-character tables. Context-sensitive casing can differ from the Rust target. Invalid JSON returns `Err` and error text can differ between runtimes. The parser rejects duplicate keys, bad surrogate pairs, non-finite values, nesting above 64 containers and inputs over 1 MiB.

### Memory and evaluation

Every expression is evaluated once, in source order. The emitter generates explicit branches for short-circuit evaluation and early returns for `?`. Type parameters use the same runtime value representation after static checking. Lists, arrays and maps have value semantics. A saved snapshot keeps its contents after the original binding changes.

For `xs = push(xs, value)`, `xs = set(xs, i, value).unwrap_or(xs)`, `m = put(m, k, v)` and `m = remove(m, k)` the C11 backend can reuse an exclusively held buffer. The first update copies shared storage. An append to shared storage reserves four slots beyond the existing length. A full exclusive buffer grows by one eighth of its length plus four slots. Each key or value is evaluated before writing. A copy, function argument or loop over the collection protects the previous version by marking its buffer shared. Length, membership and lookup operations can inspect the receiver without publishing it.

Ordered maps retain binary search and sorted iteration. A search stops on an exact match or returns the insertion position in key order. Inserting and removing keys can still shift subsequent entries. The collector traces the occupied slots and counts the whole allocation, including spare capacity, towards its heap threshold.

Krygo's [host runtime](../src/backend/host/values.h) traces live frame slots with an iterative mark-and-sweep collector. It clears expired temporaries, checks the allocation threshold at statements with managed values and at loop boundaries and reclaims unreachable blocks. Scalar-only functions use named C locals so the C compiler can keep them in registers. Functions with managed values use contiguous slots for the collector. The collector starts at 32 KiB. After a sweep it allows an additional 32 KiB plus a quarter of the retained heap. When more than half the heap survived, that fraction rises to one half. Set `KRYGO_MEMORY_STATS=1` for live bytes after final collection, peak allocated object bytes and collection count. These measurements exclude stack frames, static literals, transient I/O buffers and system library allocations.

The marker treats strings as leaves. Small objects have 16-byte size classes up to 512 payload bytes. The runtime resets the header before reuse and drops cold classes at the next sweep. Free lists retain at most 112 KiB including headers. A separate slot keeps one detached text buffer up to 16 KiB. Both caches are released at exit.

Set `KRYGO_GC_STATS=1` to report block reuse, peak reserved bytes (managed objects plus both caches), cached bytes at exit, fresh managed allocations and scratch buffer hits. The total and longest collection times are estimates in microseconds using C `clock()`. Timer precision varies by platform and short sweeps can round to zero. Detailed timing is disabled by default.

The emitter skips the container for a direct field projection from a record literal and still evaluates every field in order. Trimming a freshly joined string can reuse its storage if the result has a single consumer. Singleton joins preserve aliases and always use ordinary immutable trimming.

In a C11 call, the caller keeps arguments alive until the return. When the result is scalar, the callee can read a collection without forcing the next update to copy it. Publishing a snapshot inside the callee still disables in-place edits. Map literals reserve their entry space once. A statement such as `m = put(m, k, m[k].unwrap_or(0) + points)` can use a single lookup when both keys are the same variable or literal. Fallback and right-hand expressions still run in order.

C functions pass concrete `Int`, `Float` and `Bool` parameters and results as native values. Generic parameters stay tagged. A new binding takes ownership of the slot holding its initializer. When short-lived values expire, the collector only needs the tags of references cleared. Integer and boolean output bypasses the managed heap. On Linux and macOS, the single-threaded host runtime reads buffered input with `getc_unlocked`.

If both branches adjust the same integer variable by a constant, the emitter selects one offset and checks the addition once. On x86-64, a variable remainder can use 32-bit unsigned division when both operands fit. The runtime checks for zero and signed overflow first. Negative and larger operands keep the signed 64-bit path.

The C11 emitter shares identical string literals across the generated program. These immutable strings live in static storage. Runtime strings still carry an explicit byte length, including when they contain a NUL. Short input lines use a stack buffer. Longer lines are assembled before validation so a multibyte character can cross a chunk boundary. Empty delimiters split at Unicode scalar boundaries.

Literal strings carry their Unicode scalar counts. Concatenation, joins and trims propagate known counts where possible. The first `len` on an uncached string counts UTF-8 continuation bytes in groups of eight and finishes any remaining bytes individually. The header caches nonzero scalar counts that fit in 32 bits. `trim` scans inwards from both ends. When `text::join` receives a list literal, the emitter keeps the parts in live slots through evaluation of the separator and skips allocating the list. Case conversion and unequal-width replacements start with 128 bytes of local scratch space and grow dynamically as needed.

The [Cargo build script](../build.rs) computes Unicode case ranges once when building the compiler. The emitter includes only the directions a program uses. Range entries store UTF-8 byte offsets and widths, so expansions such as `ß` to `SS` work without a pointer per character. The C11 runtime still converts one scalar at a time. Contextual rules such as Greek final sigma can differ from the Rust backend.

When an indexed lookup or `parse_int` is immediately followed by `unwrap_or`, the host can return the selected value without allocating the intermediate variant. The fallback expression is still evaluated on success. A stored `Option` or `Result` retains its normal representation.

The [paired C11 comparison](../benchmarks/README.md#compare-two-c11-builds) measures build times, output sizes and runtime on the same host. [Results against 0.7.1](../benchmarks/results/c11-builds/README.md) also include separate allocation measurements on Linux.

### A first scalar program

From the repository root on Linux x86-64, run these commands.

```sh
krygo build examples/native/main.kg --target native -o season
./season
krygo test examples/native/main.kg --target native
krygo run examples/fibonacci.kg --target native
```

The [season example](../examples/native/main.kg) imports [a scoring library](../examples/native/cup.kg) and prints `Vértice · 68 points`. Run the same source with `krygo run examples/native/main.kg --target wasm` on Windows, macOS or Linux.

## Cross-compiling scalar programs

```sh
krygo build examples/native/main.kg --target elf -o season.elf
krygo build examples/native/main.kg --target pe -o season.exe
krygo build examples/native/main.kg --target macho -o season.macho
```

Build works across platforms. `run` and `test` require a compatible host. Use `chmod +x season.macho` if the transfer to macOS lost the executable bit. These explicit targets reject unsupported programs instead of invoking a local C compiler.

The PE writer emits a console image with separate executable code and writable imports. A Win64 bridge calls `GetStdHandle`, `WriteFile` and `ExitProcess` in kernel32. The arm64 encoder emits position-independent code, an import table for libSystem and a deterministic ad hoc signature covering every 4 KiB code page. This signature carries no developer identity or notarization. The encoder limits combined code and literal data to less than 128 MiB and stack frames to 16 MiB. Both encoders retry partial writes.

## Direct language subset

- `Int` is signed 64-bit. All direct encoders check overflow in addition, subtraction, multiplication, division, remainder and negation. Division truncates toward zero. Division by zero, `MIN / -1` and `MIN % -1` trap.
- `Bool` supports comparisons, `!`, short-circuit `&&` and `||`, and boolean `match`. Direct x86-64 and ARM64 calls have up to six parameters.
- Local `let` and `var` bindings, reassignment, lexical shadowing, recursion, `if`, `while`, half-open integer ranges, module imports and tests are available.
- Console output supports integers, booleans and UTF-8 strings. Use `assert` and `assert_eq` in tests and programs. Equality compares the contents of supported aggregates.
- ELF, PE, Mach-O and Wasm support the values below in local bindings and internal function signatures. Wasm exports accept `Int` and `Bool` arguments and return `Int`, `Bool` or `Unit`. Relocatable objects retain the [1.2 scalar subset](1.2.md#compile-a-driver-without-a-toolchain) and the C ABI below.
- Use `host` or `rust` for float formatting, clocks, input, JSON, files and [portable replay](1.2.md). Use `rust` for networking, threads and TLS. All function definitions in imported modules must fit the selected backend. Unsupported constructs produce `E101`. `check` alone only validates language rules.

### Direct strings and collections

| Value | Operations |
| --- | --- |
| `Float` | Binary64 arithmetic, remainder, negation and IEEE comparisons. Convert to text with the host or Rust backend. |
| `String` | Concatenation, interpolation, `str` for integers and booleans, comparison, Unicode scalar `len`, `trim`, `split` and checked `parse_int` |
| `List<Int>`, `List<String>` and lists of other supported values | Literals, `push`, `set`, `contains`, `len`, iteration, `get` and indexing |
| Fixed arrays | Literals, repetition, `set`, `contains`, `len`, iteration and checked lookup |
| `Map<K, V>` | Sorted iteration over `Int`, `Bool` or `String` keys, lookup, `contains`, `put`, `remove`, `keys`, `values`, `len` and equality |
| Records and generic records | Named construction, nested fields, assignment and structural equality |
| Enums and generic enums | Constructors with zero or more payloads, exhaustive `match`, wildcards and structural equality |
| `Option` and `Result` | Constructors, `match`, `?`, `is_some`, `is_ok` and `unwrap_or` |

The compiler specializes generic functions for each concrete type combination. See [the 1.4 direct guide](native14.md) to exercise the championship rules with the system compilers disabled.

Run the [lap adjustment example](../benchmarks/host/list.kg) to verify that updating a list preserves the original snapshot. It prints `737130486`.

```sh
krygo run benchmarks/host/list.kg --target native
krygo test benchmarks/host/list.kg --target wasm
```

The compiler keeps simple [literal text, flat records and small arrays](1.2.md#compile-a-driver-without-a-toolchain) in scalar slots when the entire program fits. For dynamic values it emits the [runtime routines](../src/backend/lower/runtime.rs) used by the program. Type expansion for this representation is bounded at 64 levels and 1,024 nodes per value. A negative or out-of-range index yields `None`. The fallback to `unwrap_or` is evaluated even on success.

An ordered map stores sorted key-value pairs. Lookups use binary search. Insertion and removal may move the tail. Reassigning `m = put(m, k, v)` or `m = remove(m, k)` can reuse the same storage once the map is private. Publishing a snapshot or iterating over a map protects the old view.

A list view keeps its logical length. Appending can extend unused space beyond that length without changing a saved view. Updating `xs = set(xs, i, value).unwrap_or(xs)` first copies the buffer and then reuses the private copy until another binding, function argument or iteration shares it. Strings keep separate byte and scalar counts, so an embedded NUL does not truncate a string.

Dynamic storage uses a checked arena of 64 MiB by default. Set `KRYGO_DIRECT_ARENA_MIB` to an integer from 1 through 1024 when compiling a managed program. Native images reserve zero-filled writable pages separately from code. Wasm grows in 64 KiB pages on demand and keeps memory private for modules without console output. [Instrument the program to measure arena usage](native14.md#measure-the-arena) with `KRYGO_DIRECT_STATS=1`.

The compiler reclaims temporaries on return from functions producing `Int`, `Float`, `Bool` or `Unit` and between iterations that keep no new references in outer bindings. It can also rewind on entry to a new iteration when every changed outer reference is overwritten before use. The final values stay available after the loop. When only strings escape an iteration, the allocator can also compact surviving values into the loop region and reclaim discarded text. Other allocations can remain until an enclosing scope reclaims them or the program exits. Native executables report `direct memory limit exceeded` and exit with status 1 on exhaustion. Wasm traps. The `host` and `rust` targets support workloads that require more general reclamation.

### Direct optimizations

The compiler removes functions outside the call graph of exported, entry and foreign symbols, along with their private literals. It computes that graph before inlining. The scalar optimizer propagates constants and merges agreement across branches. It preserves checked arithmetic traps and discards variable assumptions at loop boundaries. It inlines small straight-line scalar helpers in loop tests and bodies, with a budget of 128 extra slots per caller. A final call to the same function immediately followed by returning its result becomes a loop. Argument snapshots preserve evaluation order and parameter swaps. Other recursive calls still use the stack. Loop conditions joined by `&&` exit at the first false test. When branches only adjust the same integer by a constant, the compiler can select the amount and perform a single checked addition. Nested tests are eligible for eager evaluation only when they compare integer variables or literals.

The machine encoders rank slots by read frequency, weighting loops more heavily. Slots whose live intervals do not overlap can reuse a register. Values that stay entirely between calls can use volatile registers even in functions that call other functions. Loop-carried values stay live across the back edge. Temporaries within a single iteration can reuse registers as their intervals end. Up to five callee-saved registers on x86-64 and ten on ARM64 can carry values across calls. ARM64 arithmetic operates directly on these registers. Compact branches reach a shared trap at the end of the function, with longer branches for functions at least 1 MiB in size.

The x86-64 and ARM64 encoders use immediate operands for single-definition literals. An adjacent branch can consume comparison flags directly. A result used once by the next operation can stay in RAX or x0. A leading comparison that returns the first argument unchanged can return before allocating the stack frame. Division keeps its zero and overflow guards unless the divisor is a safe literal or a positive counter whose only updates are checked nonnegative increments.

The native encoders write to standard output through Linux system calls, Windows kernel32 or macOS libSystem. Each reports arithmetic and assertion failures to standard error before exiting with status 1. Wasm failures trap. A direct executable has no runtime flag parser.

## WebAssembly

A library exports public functions declared in its root module. Private functions and imported helpers stay internal. Applications export `main`, which the host invokes explicitly. Integer and boolean values cross the boundary as `i64`, represented by JavaScript `BigInt`. Boolean inputs treat zero as false and other values as true. Outputs use `0n` and `1n`.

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

Console modules use [a small host interface](../support/wasm/run.cjs). `krygo.write(offset: i32, length: i32)` reads a UTF-8 span from the exported `memory`. `krygo.integer(value: i64)` writes one decimal number. The module emits its own newlines. Each import is present only when needed. Read `memory.buffer` at each write, as growth can invalidate an earlier view. The console ABI is specific to Krygo and does not require WASI.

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

On the direct ELF, PE and Mach-O paths the second build reports reused and compiled functions on stderr. Try editing the point values in `cup.kg` before building to a third filename. The compiler validates the complete module graph on every invocation, reuses unchanged function bodies and rebuilds the final layout, data, relocations and exports. An inlined helper change also invalidates callers that contain its old instructions. Changed indices or data offsets can require additional recompilation. A cache entry is checked against the complete lowered function key. Truncated or damaged entries are rebuilt.

The host path caches one linked image per translation unit. The cache key includes the complete generated C source, driver name, version output and optimization flags. Use a fresh directory after changing the system SDK, linker or toolchain environment.

The default backend forwards `--incremental DIR` to Rust's incremental compiler. It does not report the direct encoder's counters. TLS builds use a separate Cargo environment and reject this option. Use a private, trusted local cache directory. Keep it out of version control. Removing the directory between builds simply starts a fresh cache.

The [benchmark suite](../benchmarks/README.md) measures builds without this option so full compilation times are comparable.

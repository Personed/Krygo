# Direct compilation in Krygo 1.4

The built-in encoders can run the Vértice championship rules on Linux x86-64, Windows x86-64, macOS ARM64 and WebAssembly. Start with the [command tests](../examples/vertice/commands.kg). They parse race grids, reject duplicate payouts and rank drivers across multiple championships.

```sh
krygo test examples/vertice/commands.kg --target native
krygo test examples/vertice/commands.kg --target wasm
krygo run benchmarks/host/map.kg --target native
```

Both test runs report eight passing tests. The [map example](../benchmarks/host/map.kg) prints `81995244`. Use `--target elf`, `--target pe` or `--target macho` on the matching host to require the built-in encoder. The `native` option can fall back to C11. WebAssembly execution uses Node.js.

The [conformance suite](../tests/native14.py) runs these checks with `CC` and `RUSTC` pointing to missing programs. It also builds a driver from [season.txt](../examples/vertice/season.txt) for all four formats and checks the result on the local platform and Wasm. The player earns 68 points and 13,350 credits. The interactive driver, JSON profiles and replay still require the [host or Rust backend](backends.md#native-applications).

## Collection semantics

Maps support integer, boolean and string keys. The last value for a duplicate key wins. Iteration, `keys` and `values` follow ascending key order, including when the loop reassigns the original map. A private buffer can be reused on reassignment. Saving a snapshot, passing an escaping argument or iterating protects the previous contents. Lookup uses binary search. Moving the suffix on insertion or removal can take linear time.

Generic records, enum payloads and function arguments use their concrete types. A work queue shares each instantiated function across callers and recursive calls. The direct backend permits up to 1,024 concrete function instantiations per compilation. Layout expansion is bounded to 64 levels and 1,024 type nodes per value. Recursive layouts that exceed these limits produce `E101`. The [collections example](../examples/collections.kg) uses generic types, matching and early returns with `?`.

`trim` removes Unicode whitespace. `split` preserves empty fields and splits an empty delimiter at Unicode scalar boundaries, including an empty string at each end. Text lengths count Unicode scalars. `Float` arithmetic and comparisons use binary64. Float formatting requires the host or Rust runtime. The [Wasm export interface](backends.md#webassembly) and [relocatable object ABI](backends.md#calling-c-and-exporting-krygo) retain their scalar boundaries.

## Measure the arena

Set these environment variables **when compiling**. For `run` and `test` the CLI compiles before execution. With `build` the settings become part of the output.

```sh
KRYGO_DIRECT_ARENA_MIB=1 KRYGO_DIRECT_STATS=1 krygo run benchmarks/host/map.kg --target wasm
```

- `KRYGO_DIRECT_ARENA_MIB` sets the arena size in MiB, including its header. The default is 64. Managed compilation rejects values outside 1 through 1024 with `E102`.
- `KRYGO_DIRECT_STATS=1` adds a line such as `krygo direct: peak=80584 allocations=26` to standard output after successful execution of an application using the arena. The peak measures the largest number of bytes reserved by the allocator, including alignment and spare capacity. The count includes allocations made before rewinds. It excludes static literals, the arena header, stack frames and the host's memory usage. Ordinary builds and pure libraries omit this reporting code.

Native images reserve virtual address space and leave physical page commitment to the operating system. Wasm begins with the pages needed by literals and the arena header, then requests only the additional 64 KiB pages it needs. Rewinding the allocator makes space reusable. Wasm keeps the pages it has already obtained. If allocation exceeds the configured bound, native applications exit with status 1 and Wasm traps.

In this example the next iteration always replaces the previous string before reading it. One MiB is enough for a million replacements. The final string remains valid.

```rust
fn main() uses Console {
    var last = ""
    for i in 0..1000000 {
        last = "Piloto {i}"
    }
    print(last)
}
```

When only strings escape an iteration, the allocator can compact carried values even if a loop reads a previous string or saves a conditional alias. After 32 KiB of additional allocations it checks for adequate scratch space and an estimated recovery of at least half the loop region. It copies live UTF-8 data into a temporary contiguous span, then slides the span to the loop’s starting position. Static and pre-loop references keep their original addresses.

Loops retaining other kinds of references or accumulating large live values can keep allocations until an enclosing scope exits. Account for that storage when choosing a limit. The [memory tests](../tests/native14.py) exercise one million unconditional replacements and one million more with persistent aliases in a single 1 MiB arena.

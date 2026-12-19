# Projects and local packages

Start a project and add a library without network access. The CLI generates both starter files and their tests.

```sh
krygo new league
cd league
krygo new --lib scoring
krygo add points scoring
krygo info
```

Use the following program in `main.kg`. The generated `scoring/lib.kg` exports `double`.

```rust
import points as scores

fn main() uses Console {
    print(scores::double(21))
}

test "race total" {
    assert_eq(scores::double(25), 50)
}
```

```sh
krygo check
krygo test
krygo run
krygo build -o league-app
```

The test runner executes the library test and the application test. The application prints `42`. From the parent directory, `krygo run league` selects the same entry point. Output paths, runtime grants and recordings are relative to the shell's working directory.

## Manifest

`krygo init [DIR]` creates a manifest for an existing directory. It leaves existing `main.kg` and `.gitignore` files intact and refuses to replace a manifest. `krygo new DIR` and `krygo new --lib DIR` require a fresh directory.

```toml
[package]
name = "league"
version = "0.1.0"
entry = "main.kg"

[dependencies]
points = "scoring"
```

Krygo 0.3 accepts this subset of TOML. Use one double-quoted value per line. Comments begin with `#`. Names are ASCII identifiers, versions have three numeric components, and the optional entry defaults to `main.kg`. Paths are relative to the manifest directory and use forward slashes. Absolute paths, parent components, backslash escapes and unknown keys are rejected.

- `krygo info [DIR]` displays the package, its entry point and the registered libraries.
- `krygo add NAME DIR` registers a directory inside the project containing `lib.kg`. `krygo remove NAME` removes just the registration. Both commands edit the current directory's manifest.
- `check`, `run`, `test`, `build` and `replay` accept a file or a directory. An explicit file uses its own directory for sibling imports and manifest discovery. Select a project directory to honor a manifest with a nested entry such as `src/start.kg`.
- A directory without a manifest uses `main.kg`. A library can be checked and tested without a `main` function.

Dependencies are local source trees. The root manifest supplies the package names for the whole build. Put shared dependencies in that manifest too. The CLI never downloads code, runs package hooks or grants capabilities through a manifest. Commit the dependency sources with your project for reproducible builds. Registry downloads, transitive version solving and lockfiles remain future work.

## Names and visibility

| Declaration | Resolves to | Example use |
| --- | --- | --- |
| `import scores` | Sibling `scores.kg`, unless `scores` is a registered package | `total()` or `scores::total()` for a sibling |
| `import scores as s` | Same module, with qualified access | `s::total()` |
| `import league::table` | `league/table.kg` under the entry directory | `table::row(1)` |
| `import points` | Registered `scoring/lib.kg` from the example | `points::double(21)` |
| `import std::text as t` | Built-in standard module | `t::upper("Krygo")` |

A sibling import inside `league::table` resolves relative to `league`. Explicit paths with multiple segments start at the entry directory or a registered package. The `std::` namespace is reserved. Use a fresh alias if namespaces collide. The compiler reports ambiguous open imports at the point of use.

Only declarations marked `pub` in a directly imported module are accessible. Qualifiers work in types, constructors, calls and patterns, including `scores::Standing` and `scores::Status::Finished`. Each logical module loads once. Dependency tests execute before their importer's tests. Only the root can declare `main`.

See the [standard library](stdlib.md) for effect declarations and the [Vértice package](../examples/vertice/README.md) for a project with a custom entry.

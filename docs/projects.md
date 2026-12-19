# Projects and packages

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

Krygo accepts this subset of TOML. Use one double-quoted value per line. Comments begin with `#`. Names are ASCII identifiers, versions have three numeric components, and the optional entry defaults to `main.kg`. Paths are relative to the manifest directory and use forward slashes. Absolute paths, parent components, backslash escapes and unknown keys are rejected.

- `krygo info [DIR]` displays the package, its entry point and the registered libraries.
- `krygo add NAME DIR` registers a directory inside the project containing `lib.kg`. `krygo remove NAME` removes just the registration. Both commands edit the current directory's manifest.
- `check`, `run`, `test`, `build` and `replay` accept a file or a directory. An explicit file uses its own directory for sibling imports and manifest discovery. Select a project directory to honor a manifest with a nested entry such as `src/start.kg`.
- A directory without a manifest uses `main.kg`. A library can be checked and tested without a `main` function.

Local dependencies are source trees. Commit them with your project for reproducible builds. The root manifest supplies package names for the whole build. A manifest cannot grant runtime capabilities. See [remote Git packages](#remote-git-packages) for explicitly fetching dependencies.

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

## Remote Git packages

The application can pin a public Git repository or a source directory in a monorepo. This example uses the [sample library](../examples/scoring) in Krygo's own repository.

```sh
krygo new season
cd season
krygo add cup --git https://github.com/Personed/Krygo.git --rev main --subdir examples/scoring
```

Replace `main.kg` with the following program.

```rust
import cup

fn main() uses Console {
    print(cup::score([1, 2, 1]))
}
```

`krygo run` prints `68`. The first install writes the dependency into `krygo.toml`, records the resolved commit and source snapshot in `krygo.lock` and caches UTF-8 modules under `.krygo/`. Commit the manifest and lock together. Leave the cache out of version control.

```toml
[dependencies]
cup = "git+https://github.com/Personed/Krygo.git#main:examples/scoring"
```

| Command | Behavior |
| --- | --- |
| `krygo fetch` | Resolve missing or changed declarations. Reuse matching pins. |
| `krygo fetch --locked` | Restore a missing cache using exact pins. Fail for missing or stale entries. |
| `krygo update cup` | Resolve the selected dependency again. Omit the name to refresh all Git dependencies. |
| `krygo remove cup` | Remove its registration and pin. Leave cached sources in place. |

`--rev` defaults to `HEAD`. It also accepts branches, tags, full commit IDs and stable version ranges. Quote ranges in the shell. `'^1.2.0'` selects the newest compatible stable 1.x tag, `'~1.2.0'` stays in 1.2.x and `'^0.2.1'` stays in 0.2.x. The first nonzero component is fixed for caret ranges. Tags may start with `v`. Prereleases do not participate in range resolution. `--subdir` is optional and selects the directory containing `lib.kg`.

Git is required for remote packages, including offline snapshot verification. A cached `check`, `test`, `run` or `build` never contacts the remote. If a cached source changes, move the reported snapshot folder aside and run `krygo fetch --locked` to restore it. A lock records what was selected. Review a dependency before trusting its code.

Use a public HTTPS clone URL without credentials, queries or redirects. A static Git server on `http://127.0.0.1:PORT` is supported for local tests. The package manager reads Git objects directly, without checking out a working tree, running package hooks or fetching submodules. A package must contain `lib.kg` and can include up to 256 regular UTF-8 `.kg` modules. Module path segments must be Krygo identifiers. Source limits are 1 MiB per file and 8 MiB per package. The root manifest supplies all dependencies. There is no hosted registry or transitive dependency solver.

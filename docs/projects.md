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

Local dependencies are source trees. Commit them with your project for reproducible builds. Dependency aliases share one namespace across all reachable manifests. A manifest cannot grant runtime capabilities. See [remote Git packages](#remote-git-packages) for explicitly fetching dependencies.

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

## Package registry

A registry is a Git repository with a UTF-8 [`krygo-index`](../krygo-index) file at its root. The default is the current HEAD of `https://github.com/Personed/Krygo.git`. To use the catalog shipped with the stable release, append `--rev v1.0.2` to both registry commands below.

```sh
krygo search championship
krygo new standings
cd standings
krygo add scoring
krygo tree --json
krygo fetch --locked
```

The bundled entry points to a specific commit of the [scoring library](../examples/scoring). Import `scoring` and call `scoring::score([1, 2, 1])` to get 68. Run this example with the default Rust backend because it uses parallel tasks. Commit `krygo.toml` and `krygo.lock`. A registry lookup writes the selected Git source to the manifest. After installation, fetching, updating or checking that dependency never reads the index. Changing the index alone has no effect on an installed package.

- `krygo search [TERM]` lists entries in name order. The optional substring matches names and descriptions case-insensitively.
- `krygo add NAME` uses the indexed source. `--version '^1.2.0'` or `--version '~1.2.0'` overrides the package selector. An exact stable tag such as `--version v1.2.7` selects that literal tag. The package repository must provide matching tags.
- Both commands accept `--registry URL` and `--rev REF`. The revision selects the **index**. Pin it to a reviewed commit to choose a particular catalog. With `add NAME --git URL`, `--rev` continues to select the **library**.
- To publish a catalog, commit a regular file with the first line `krygo-index 1`, then one row per package. Separate the identifier, Git source and short description with single tabs. Use a unique identifier other than `std`, a valid Git source from the registry's origin and a nonempty description without control characters. Krygo validates the entire index, which may be at most 1 MiB. Review package changes through ordinary pull requests.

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
| `krygo remove cup` | Remove its registration and prune pins no longer needed by any library. Keep cached sources in place. |

`--rev` defaults to `HEAD`. It also accepts branches, tags, full commit IDs and stable version ranges. Quote ranges in the shell. `'^1.2.0'` selects the newest compatible stable 1.x tag, `'~1.2.0'` stays in 1.2.x and `'^0.2.1'` stays in 0.2.x. The first nonzero component is fixed for caret ranges. Tags may start with `v`. Prereleases do not participate in range resolution. `--subdir` is optional and selects the directory containing `lib.kg`.

Git is required for remote packages, including offline snapshot verification. A cached `check`, `test`, `run` or `build` never contacts the remote. If a cached source changes, move the reported snapshot folder aside and run `krygo fetch --locked` to restore it. A lock records what was selected. Review a dependency before trusting its code.

Use a public HTTPS clone URL without credentials, queries or redirects. If a managed network requires a custom CA bundle, set `GIT_SSL_CAINFO` to its absolute path. Certificate verification stays enabled. A static Git server on `http://127.0.0.1:PORT` is supported for local tests. The package manager reads Git objects directly, without checking out a working tree, running package hooks or fetching submodules. A package must contain `lib.kg`. A snapshot holds up to 256 regular UTF-8 files, including `.kg` modules and the optional package-root `krygo.toml`. Module path segments must be Krygo identifiers. Source limits are 1 MiB per file and 8 MiB per package.

## Transitive dependencies

Consider a project that depends on `cup` and a `cup/krygo.toml` that declares `points = "points"` under `[dependencies]`. The compiler resolves `import points` in `cup/lib.kg` to `cup/points/lib.kg`. Local paths are relative to the declaring manifest and must stay inside the project. `krygo info` lists edges such as `cup -> points`.

A Git library may declare other Git libraries using the same selector syntax as the application. It cannot reference local paths. Each Git origin (scheme, host and port) must occur in the root manifest. To allow a second origin, register the corresponding Git dependency in the project first. Registry search and installation can read an index. Only remote `add`, `fetch` and `update` can download libraries. Local registration and removal work against the current cache. Restore missing pins before editing other dependencies.

The resolver visits at most 128 packages and 32 levels. All aliases share one namespace. Two references to the same Git URL and package subdirectory use one pin. For example, `^1.2.4` and `~1.2.0` intersect at `~1.2.4`. Krygo selects the highest matching stable tag on a fresh resolution. A matching explicit stable tag takes precedence. A branch or commit selector must match exactly. Different repositories, paths or disjoint ranges produce a conflict with the alias and requirements.

A deeper requirement can narrow a direct one. The resolver re-evaluates the graph, dropping edges from discarded versions. It stops after 32 passes and does not search older releases for a globally compatible graph. Cycles, conflicts and nonconvergence stop the edit before the manifest or lock changes. Removing a constraint can widen a range while keeping a compatible pin. Use `krygo update NAME` to select the latest matching tag.

Use `krygo tree [DIR]` to see each package once, with the selected Git source, full commit and outgoing edges. `--json` returns the root name and direct `dependencies` plus a sorted `packages` array. Each package has `name`, `source`, `commit` and `dependencies`. Local packages have null source and commit. The command checks the installed graph offline.

- `krygo fetch --locked` restores exact revisions and checks the complete set of pins, including indirect dependencies.
- `krygo update points` refreshes that package even when it is only a transitive dependency. An updated manifest can add or remove other dependencies.
- Removing the last reference to a Git library drops its pin. Old cached snapshots stay on disk.
- The source snapshot includes the remote manifest. Older 0.4 pins can still be restored without that file. Use `krygo update` to adopt the new manifests.

See [Krygo 1.1](1.1.md) for publishing, checking for updates, running workspace commands and generating documentation.

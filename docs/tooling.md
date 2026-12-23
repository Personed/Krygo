# Formatting and editor integration

The formatter uses Krygo's lexer and parser. It recognizes statement boundaries, type arguments, comparisons, unary operators, map literals and match arms. It keeps comments and string contents, uses four spaces for indentation and emits LF line endings.

```sh
krygo fmt path/to/main.kg
krygo fmt --check examples
krygo fmt --stdin < examples/hello.kg
```

With no path, `fmt` walks the working directory. It recursively selects `.kg` files, skipping links, hidden subdirectories, `target` and `node_modules`. The CLI parses the full selection and checks that a second formatting pass is stable before replacing any file. Each changed file is written through a temporary file in the same directory. `--check` prints paths that would change and exits with status 1 if any differ. `--stdin` writes only formatted source to stdout.

## Compiler diagnostics

```sh
krygo check --json examples/tasks.kg
krygo check --json --stdin examples/tasks.kg < examples/tasks.kg
```

The second form reads the current editor buffer while using the supplied filename to resolve imports. Successful validation prints `{"ok":true}`. The first source diagnostic prints a JSON object and exits with status 1.

```json
{"ok":false,"file":"main.kg","line":1,"column":8,"code":"E040","message":"print requires Console. Declare 'uses Console' on f or pass the value in"}
```

Lines and columns are one-based. Columns count Unicode scalar values. The filename can refer to an imported module. CLI usage errors, malformed project metadata, missing toolchains and I/O errors use stderr.

## Incremental checks

```sh
krygo check examples/vertice --incremental target/checks --json
krygo check examples/vertice --incremental target/checks --json
```

Use a trusted local directory. Matching inputs skip parsing and checking. The progress line `incremental check: checked 1, reused 48` counts modules. Set `KRYGO_CHECK_STATS=1` for a body count. Krygo 1.1 reuses resolved symbols and declarations, checks individual changed bodies and keeps the last successful table alongside cached JSON errors. Every hit resolves imported paths and validates contents again. See [invalidation and diagnostics](1.1.md#edit-a-project).

The 1.3 check cache uses variable-length offsets, shared declaration layouts and grouped SHA-256 fingerprints. A signature edit invalidates that declaration and the bodies using it, including qualified calls, named callbacks and tests. If only a callee's body changes, callers keep their previously validated contracts. Multiple edits can select additional bodies. Changes to types, public names, imports or declaration counts can require a full check. Cache entries are compiler-specific. The compiler rebuilds damaged or obsolete entries.

For a large graph the incremental checker parses independent leaf modules on up to four threads. File numbers, name resolution and diagnostic priority still follow the ordinary depth-first traversal. Repeated declaration spellings share storage within one project.

## Persistent compiler

Use `krygo check-server [PATH] [--incremental DIR]` for a sequence of checks or WebAssembly builds against one file or project. The default path is the current directory. The server uses stdin and stdout, opens no listening socket and never executes the program. It keeps one successful project in memory, including its source texts, symbols and typed functions. Close stdin to release the session. With an explicit private cache, a clean end of input also saves typed functions for the next session. [See cache lifetime and privacy](1.4.md#check-edit-and-test).

| Request | Result |
| --- | --- |
| `check\n` | Read the entry and its imports from disk. |
| `check N\n` followed by exactly N UTF-8 bytes | Replace the entry text for this request. Imports still come from disk. |
| `wasm\n` or `wasm N\n` followed by N bytes | Check the same inputs and return the WebAssembly module as lowercase hexadecimal in the `wasm` field. |

Use binary pipes. A header ends with LF or CRLF and fits in 64 bytes including the line ending. The optional unsigned decimal byte count can range from zero to 67,108,864. The next header begins immediately after the payload. Invalid framing, truncated input and invalid UTF-8 terminate the process with an error on stderr.

Each valid request gets one flushed JSON line. A successful check reports whether all inputs matched (`reused`) and the number of bodies checked (`bodies`). A source diagnostic has the same fields as `check --json`. I/O and manifest failures return `ok` set to false with a `message`. These errors leave the server available for the next request.

```python
import json
import subprocess

with subprocess.Popen(
    ["krygo", "check-server", "examples/hello.kg"],
    stdin=subprocess.PIPE, stdout=subprocess.PIPE,
) as compiler:
    source = "// pontuação\npub fn answer()->Int{return 42}".encode("utf-8")
    for action in ("check", "wasm"):
        compiler.stdin.write(f"{action} {len(source)}\n".encode() + source)
        compiler.stdin.flush()
        response = json.loads(compiler.stdout.readline())
        if not response["ok"]:
            raise ValueError(response)
        print(action, response["reused"], response["bodies"])
    module = bytes.fromhex(response["wasm"])
    compiler.stdin.close()
```

The second request above emits the already checked program. Every request still resolves the manifest and current imports. An isolated edit with stable source positions can replace one typed body. A structural edit rebuilds declarations and reuses unaffected functions only when signatures, dependencies and positions remain valid. A failed check keeps the previous good snapshot. Rust embedders can use `CompilerSession::check` and `CheckedProgram::binary` directly.

## Project symbols

```sh
krygo symbols examples/scoring
krygo symbols examples/vertice --json
```

The compiler parses the entry and reachable imports. It lists functions, structs, enums and tests with their original names, including private declarations. JSON entries contain `file`, `line`, `column`, `kind`, `name` and `public`. Positions use the same one-based scalar columns as diagnostics. Use `--stdin` for the entry buffer. Type errors can still be indexed. Syntax and import errors stop indexing for that root.

In a trusted VS Code workspace, **Go to Symbol in Workspace** searches open Krygo buffers and projects with a `krygo.toml`. The 1.2 editor sends multiple unsaved sources to the compiler for open modules. **Krygo: Show Package Dependencies** displays the active directory's installed graph. The `krygo.incrementalChecks` setting defaults to on in 1.1.

## Go to Definition

```sh
krygo definition examples/tasks.kg 16 40
```

The command accepts a file, line and column. Add `--stdin` to supply an unsaved root buffer. Use [`--buffers`](1.2.md#work-across-unsaved-modules) for several unsaved modules. Import visibility and offline package checks still apply. The result is a JSON object with `file`, `line` and `column`, or `null` when the cursor has no source target. Ambiguous imports, private names and syntax errors produce diagnostics on stderr.

In VS Code, press **F12** on a module alias, a function, a record, an enum, a qualified variant or a local variable. The compiler follows imported declarations across files. Built-ins, comments, fields and text inside string literals have no target. Save dependent files before looking up changed declarations.

## Visual Studio Code

Download the `krygo-vscode` artifact from the [Compiler workflow](https://github.com/Personed/Krygo/actions/workflows/ci.yml), extract it and select **Extensions → Install from VSIX**. Configure `krygo.compilerPath` if the compiler is outside PATH. The [extension guide](../editors/vscode/README.md) covers snippets, completions, live checks and commands.

```json
{
    "[krygo]": {
        "editor.defaultFormatter": "personed.krygo",
        "editor.formatOnSave": true
    }
}
```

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

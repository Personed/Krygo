# Krygo for Visual Studio Code

Open a `.kg` file to activate Krygo. Install the [Krygo compiler](https://github.com/Personed/Krygo) on your PATH or set `krygo.compilerPath` to an absolute executable path in user settings. The compiler and extension should both be version 1.1 or later.

- **Go to Symbol in Workspace** searches open buffers and the reachable modules in projects with a `krygo.toml`. The extension refreshes its index on source, manifest or lock changes.
- **Krygo: Show Package Dependencies** prints direct and transitive dependencies in the Krygo output channel. Run the command from a file in the package root.
- Function-level checks and cached diagnostics are enabled by default in workspace storage. Disable `krygo.incrementalChecks` to run full checks.
- Use hover for `///` documentation, signature hints inside calls, Find All References and Rename Symbol. Review effect quick fixes, auto-imports, inlay hints and checked declaration refactors. [Language service details](../../docs/1.2.md).
- **Go to Definition** (F12) follows local variables, package imports, aliases, public functions, types and qualified enum variants. It uses the current buffer and saved dependencies.
- **Format Document** uses `krygo fmt --stdin`. Set `"editor.defaultFormatter": "personed.krygo"` in your `[krygo]` settings to format on save.
- Right-click a `.ktr` file and select **Krygo: View Recording Timeline (Redacted)** with Krygo 1.3 or newer. Compare event counts by kind, find recorded errors and jump to an event number. **Krygo: Inspect Recording (Redacted)** opens the plain text list. Both commands keep values hidden. Treat the original recording as private.

- **Problems** shows the first compiler error as you edit. Checks include unsaved edits to the active file and imported modules. Disable automatic checks with `krygo.diagnostics`.
- Type `std::` to list modules, then use `task::` or an imported alias to list its functions. The Outline lists functions, records, enums and tests.
- Use **Krygo: Run Current File**, **Test Current File**, **Build Current File** or **Check Current File**. Run, test and build save the current file and launch a process task in its directory.
- Choose `krygo.target` for Run, Test and Build. The default `rust` backend supports the full Krygo runtime. `native` selects a local executable. `host` always uses GCC or Clang. The scalar targets are `elf` for Linux x86-64, `pe` for Windows x86-64, `macho` for Apple silicon and `wasm` for Node.js. Build works across platforms. Run and Test require a compatible system. Use the CLI for explicit C linking or a trusted incremental cache.
- The extension requires a trusted local workspace to run the compiler. Grants are never added automatically. Run the CLI in a terminal when a project needs file or network permissions.

## Install a local VSIX

Use the `krygo-vscode` artifact from the matching [CI run](https://github.com/Personed/Krygo/actions) for development versions. For a published version download the matching VSIX from [Krygo releases](https://github.com/Personed/Krygo/releases) and choose **Extensions → Install from VSIX**. You can also run `code --install-extension krygo-1.3.0.vsix`.

## Develop

Open `editors/vscode` in VS Code and press F5. Build the compiler with `cargo build --locked` from the repository root and run `node --test editors/vscode/test/core.test.js`. With Node 22 or newer, run `npx --yes @vscode/vsce@3.6.2 package --no-dependencies --skip-license` from this directory to generate a VSIX. The extension has no npm runtime dependencies.

## Debug a recording

Use the matching Krygo 1.4 compiler in a trusted workspace. From the repository root, run `krygo run examples/session.kg --record session.ktr`, then open the source and choose **Krygo Replay** in Run and Debug. The generated launch configuration uses the active file and a recording in the workspace root.

```json
{
  "type": "krygo",
  "request": "launch",
  "name": "Krygo Replay",
  "program": "${workspaceFolder}/examples/session.kg",
  "trace": "${workspaceFolder}/session.ktr",
  "stopOnEntry": true
}
```

Set breakpoints on lines that perform recorded effects. Step to advance one event and use Call Stack and Variables to inspect frames. Optional launch fields include `event` (one-based), `checkpoint` (position file) and `compare` (second recording). Locals and console output can reveal private data. The adapter launches an offline Rust replay without application grants. [Learn how checkpoints work](../../docs/1.4.md#inspect-a-replay).

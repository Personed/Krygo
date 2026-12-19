'use strict';

const vscode = require('vscode');
const path = require('node:path');
const { invoke, utf16 } = require('./core');

const kinds = {
    fn: vscode.SymbolKind.Function, struct: vscode.SymbolKind.Struct,
    enum: vscode.SymbolKind.Enum, test: vscode.SymbolKind.Event
};

function registerWorkspace(context, output, binary, isKrygo) {
    let index;
    let generation = 0;
    function invalidate() {
        generation++;
        index = undefined;
    }
    const watcher = vscode.workspace.createFileSystemWatcher('**/*.{kg,toml,lock}');
    context.subscriptions.push(watcher, watcher.onDidChange(invalidate),
        watcher.onDidCreate(invalidate), watcher.onDidDelete(invalidate),
        vscode.workspace.onDidChangeWorkspaceFolders(invalidate),
        vscode.workspace.onDidChangeConfiguration(e => {
            if (e.affectsConfiguration('krygo')) invalidate();
        }),
        vscode.workspace.onDidChangeTextDocument(e => { if (isKrygo(e.document)) invalidate(); }),
        vscode.workspace.onDidOpenTextDocument(d => { if (isKrygo(d)) invalidate(); }),
        vscode.workspace.onDidCloseTextDocument(d => { if (isKrygo(d)) invalidate(); }));

    async function collect(token, signal) {
        const manifests = await vscode.workspace.findFiles('**/krygo.toml',
            '**/{.git,.krygo,target,node_modules}/**', undefined, token);
        const buffers = new Map(vscode.workspace.textDocuments.filter(isKrygo)
            .map(doc => [doc.fileName, doc]));
        const roots = [...buffers.keys(), ...manifests.filter(m => m.scheme === 'file')
            .map(m => path.dirname(m.fsPath))];
        const symbols = new Map();
        const lines = new Map();
        for (const root of roots) {
            if (token.isCancellationRequested) return [];
            const doc = buffers.get(root);
            const cwd = doc ? path.dirname(root) : root;
            const args = ['symbols', root, '--json'];
            if (doc) args.push('--stdin');
            try {
                const rows = await invoke(binary(doc || { uri: vscode.Uri.file(root) }),
                    args, cwd, doc?.getText(), signal);
                for (const row of rows) {
                    if (token.isCancellationRequested) return [];
                    const file = path.resolve(cwd, row.file);
                    // A dirty buffer owns its declarations, even if another root
                    // still imports the saved version.
                    if (buffers.get(file)?.isDirty && file !== root) continue;
                    const uri = vscode.Uri.file(file);
                    const id = JSON.stringify([file, row.line, row.column]);
                    if (symbols.has(id)) continue;
                    if (!lines.has(file)) {
                        const text = buffers.get(file)?.getText() ??
                            Buffer.from(await vscode.workspace.fs.readFile(uri)).toString('utf8');
                        lines.set(file, text.split(/\r?\n/));
                    }
                    const line = row.line - 1;
                    const offset = utf16(lines.get(file)[line] || '', row.column);
                    const location = new vscode.Location(uri, new vscode.Position(line, offset));
                    symbols.set(id, new vscode.SymbolInformation(row.name, kinds[row.kind],
                        vscode.workspace.asRelativePath(uri), location));
                }
            } catch (error) {
                if (!token.isCancellationRequested) output.appendLine(error.message);
            }
        }
        return [...symbols.values()];
    }

    context.subscriptions.push(vscode.languages.registerWorkspaceSymbolProvider({
        async provideWorkspaceSymbols(query, token) {
            if (!vscode.workspace.isTrusted || token.isCancellationRequested) return [];
            if (!index) {
                const start = generation;
                const controller = new AbortController();
                const cancellation = token.onCancellationRequested(() => controller.abort());
                try {
                    const rows = await collect(token, controller.signal);
                    if (token.isCancellationRequested || start !== generation) return [];
                    index = rows;
                } finally { cancellation.dispose(); }
            }
            const needle = query.toLowerCase();
            return index.filter(symbol => symbol.name.toLowerCase().includes(needle));
        }
    }));
}

module.exports = { registerWorkspace };

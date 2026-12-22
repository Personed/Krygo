'use strict';

const vscode = require('vscode');
const path = require('node:path');
const { utf16, scalarColumn, invoke, snapshot } = require('./core');

const { registerWorkspace } = require('./workspace');

const language = { language: 'krygo', scheme: 'file' };
const cfg = doc => vscode.workspace.getConfiguration('krygo', doc.uri);
const binary = doc => cfg(doc).get('compilerPath', 'krygo');
const isKrygo = doc => doc && doc.languageId === 'krygo' && doc.uri.scheme === 'file';

function activate(context) {
    require('./debug').register(vscode, context);
    const diagnostics = vscode.languages.createDiagnosticCollection('krygo');
    const output = vscode.window.createOutputChannel('Krygo');
    const pending = new Map();
    const results = new Map();
    const subscriptions = context.subscriptions;
    subscriptions.push(diagnostics, output);
    require('./features').registerFeatures(context, language, binary, isKrygo);
    registerWorkspace(context, output, binary, isKrygo);
    subscriptions.push(vscode.commands.registerCommand('krygo.dependencies', async () => {
        const doc = vscode.window.activeTextEditor?.document;
        if (!vscode.workspace.isTrusted || !isKrygo(doc)) return;
        try {
            const tree = await invoke(binary(doc), ['tree'], path.dirname(doc.fileName));
            output.appendLine(tree.trimEnd());
            output.show(true);
        } catch (error) { vscode.window.showErrorMessage(error.message); }
    }));

    const openFiles=()=>new Map(vscode.workspace.textDocuments.filter(isKrygo).map(d=>[d.fileName,d.getText()]));
    const scheduleAll=doc=>{if(isKrygo(doc))vscode.workspace.textDocuments.forEach(d=>schedule(d))};
    async function recording(resource, timeline) {
        if (!vscode.workspace.isTrusted) return;
        const uri=resource|| (await vscode.window.showOpenDialog({canSelectMany:false,filters:{'Krygo recording':['ktr']}}))?.[0];
        if (!uri||uri.scheme!=='file') return;
        try {
            if (timeline) return await require('./timeline').show(vscode, binary({uri}), uri.fsPath);
            const content=await invoke(binary({uri}),['trace','inspect',uri.fsPath],path.dirname(uri.fsPath));
            const doc=await vscode.workspace.openTextDocument({language:'plaintext',content});
            await vscode.window.showTextDocument(doc,{preview:true});
        } catch(error){vscode.window.showErrorMessage(error.message);}
    }
    subscriptions.push(
        vscode.commands.registerCommand('krygo.trace', resource => recording(resource, false)),
        vscode.commands.registerCommand('krygo.timeline', resource => recording(resource, true))
    );
    function refresh() {
        diagnostics.clear();
        for (const { uri, item } of results.values()) {
            diagnostics.set(uri, [...(diagnostics.get(uri) || []), item]);
        }
    }

    function cancel(key) {
        const job = pending.get(key);
        if (job) {
            clearTimeout(job.timer);
            job.controller.abort();
            pending.delete(key);
        }
    }

    async function check(doc, signal, manual) {
        const owner = doc.uri.toString();
        const cwd = path.dirname(doc.fileName);
        const current = doc.getText();
        try {
            const args = ['check', '--json', '--stdin', doc.fileName];
            if (cfg(doc).get('incrementalChecks', true) && context.storageUri?.scheme === 'file') {
                args.push('--incremental', path.join(context.storageUri.fsPath, 'checks'));
            }
            const report = await snapshot(binary(doc), args, doc.fileName, current, openFiles(), signal);
            if (signal.aborted) return;
            if (report.ok) {
                results.delete(owner);
                if (manual) vscode.window.showInformationMessage('Krygo check passed');
            } else {
                const uri = vscode.Uri.file(path.resolve(cwd, report.file));
                const actual = uri.toString() === owner ? current :
                    openFiles().get(uri.fsPath) ?? Buffer.from(await vscode.workspace.fs.readFile(uri)).toString('utf8');
                if (signal.aborted) return;
                const line = Math.max(0, report.line - 1);
                const sourceLine = actual.split(/\r?\n/)[line] || '';
                const offset = utf16(sourceLine, report.column);
                const range = new vscode.Range(line, offset, line, utf16(sourceLine, report.column + 1));
                const item = new vscode.Diagnostic(range, report.message, vscode.DiagnosticSeverity.Error);
                item.source = 'Krygo';
                item.code = report.code;
                results.set(owner, { uri, item });
                if (manual) vscode.commands.executeCommand('workbench.actions.view.problems');
            }
            refresh();
        } catch (error) {
            if (signal.aborted) return;
            results.delete(owner);
            refresh();
            output.appendLine(error.message);
            if (manual) vscode.window.showErrorMessage(error.message);
        } finally {
            if (pending.get(owner)?.controller.signal === signal) pending.delete(owner);
        }
    }

    function schedule(doc, manual = false) {
        if (!isKrygo(doc) || !vscode.workspace.isTrusted) return;
        const key = doc.uri.toString();
        cancel(key);
        if (!manual && !cfg(doc).get('diagnostics', true)) {
            results.delete(key);
            refresh();
            return;
        }
        const controller = new AbortController();
        const job = { controller };
        pending.set(key, job);
        if (manual) return check(doc, controller.signal, true);
        job.timer = setTimeout(() => check(doc, controller.signal, false), 300);
    }

    subscriptions.push(
        { dispose: () => { for (const key of pending.keys()) cancel(key); } },
        vscode.workspace.onDidOpenTextDocument(scheduleAll),
        vscode.workspace.onDidChangeTextDocument(e => scheduleAll(e.document)),
        vscode.workspace.onDidSaveTextDocument(doc => {
            if (isKrygo(doc)) vscode.workspace.textDocuments.forEach(d => schedule(d));
        }),
        vscode.workspace.onDidChangeConfiguration(e => {
            if (e.affectsConfiguration('krygo')) vscode.workspace.textDocuments.forEach(d => schedule(d));
        }),
        vscode.workspace.onDidCloseTextDocument(doc => {
            const key = doc.uri.toString();
            cancel(key);
            if (results.delete(key)) refresh();
            scheduleAll(doc);
        }),
        vscode.languages.registerDefinitionProvider(language, {
            async provideDefinition(doc, position, token) {
                if (!vscode.workspace.isTrusted || token.isCancellationRequested) return;
                const version = doc.version;
                const controller = new AbortController();
                const cancellation = token.onCancellationRequested(() => controller.abort());
                const cwd = path.dirname(doc.fileName);
                try {
                    const column = scalarColumn(doc.lineAt(position.line).text, position.character);
                    const result = await snapshot(binary(doc), ['definition', doc.fileName,
                        String(position.line + 1), String(column), '--stdin'], doc.fileName,
                        doc.getText(), openFiles(), controller.signal);
                    if (!result || token.isCancellationRequested || doc.version !== version) return;
                    const uri = vscode.Uri.file(path.resolve(cwd, result.file));
                    const source = uri.toString() === doc.uri.toString() ? doc.getText() :
                        openFiles().get(uri.fsPath) ?? Buffer.from(await vscode.workspace.fs.readFile(uri)).toString('utf8');
                    if (token.isCancellationRequested || doc.version !== version) return;
                    const line = result.line - 1;
                    const character = utf16(source.split(/\r?\n/)[line] || '', result.column);
                    return new vscode.Location(uri, new vscode.Position(line, character));
                } catch (error) {
                    if (!token.isCancellationRequested) output.appendLine(error.message);
                } finally { cancellation.dispose(); }
            }
        }),
        vscode.languages.registerDocumentFormattingEditProvider(language, {
            async provideDocumentFormattingEdits(doc, options, token) {
                if (!vscode.workspace.isTrusted || token.isCancellationRequested) return [];
                const controller = new AbortController();
                const cancellation = token.onCancellationRequested(() => controller.abort());
                const source = doc.getText();
                const version = doc.version;
                try {
                    const text = await invoke(binary(doc), ['fmt', '--stdin'],
                        path.dirname(doc.fileName), source, controller.signal);
                    if (token.isCancellationRequested || version !== doc.version || text === source) return [];
                    return [vscode.TextEdit.replace(new vscode.Range(doc.positionAt(0), doc.positionAt(source.length)), text)];
                } catch (error) {
                    if (!token.isCancellationRequested) vscode.window.showErrorMessage(error.message);
                    return [];
                } finally { cancellation.dispose(); }
            }
        }),
        vscode.languages.registerDocumentSymbolProvider(language, {
            provideDocumentSymbols(doc) {
                const kinds = { fn: vscode.SymbolKind.Function, struct: vscode.SymbolKind.Struct,
                    enum: vscode.SymbolKind.Enum, test: vscode.SymbolKind.Event };
                const symbols = [];
                for (let i = 0; i < doc.lineCount; i++) {
                    const line = doc.lineAt(i);
                    const m = line.text.match(/^\s*(?:pub\s+)?(?:extern\s+"C"\s+)?(fn|enum|struct|test)\s+(\w+|"[^"]+")/);
                    if (m) symbols.push(new vscode.DocumentSymbol(m[2], m[1], kinds[m[1]], line.range, line.range));
                }
                return symbols;
            }
        })
    );
    for (const action of ['check', 'run', 'test', 'build']) {
        subscriptions.push(vscode.commands.registerCommand('krygo.' + action, async () => {
            const doc = vscode.window.activeTextEditor?.document;
            if (!vscode.workspace.isTrusted || !isKrygo(doc)) return;
            if (action === 'check') return schedule(doc, true);
            if (doc.isDirty && !await doc.save()) return;
            const folder = vscode.workspace.getWorkspaceFolder(doc.uri);
            const target = cfg(doc).get('target', 'rust');
            const args = [action, doc.fileName];
            if (['native', 'host', 'elf', 'pe', 'macho', 'wasm'].includes(target)) args.push('--target', target);
            const execution = new vscode.ProcessExecution(binary(doc), args,
                { cwd: path.dirname(doc.fileName) });
            const task = new vscode.Task({ type: 'krygo', action, file: doc.fileName },
                folder || vscode.TaskScope.Workspace, action, 'Krygo', execution);
            return vscode.tasks.executeTask(task);
        }));
    }
    vscode.workspace.textDocuments.forEach(doc => schedule(doc));
}

module.exports = { activate };

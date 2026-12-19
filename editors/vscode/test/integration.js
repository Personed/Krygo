'use strict';
const vscode = require('vscode');
const assert = require('node:assert/strict');

exports.run = async function () {
    const ext = vscode.extensions.getExtension('personed.krygo');
    assert.ok(ext, 'packaged extension not found');
    const uri = vscode.Uri.joinPath(vscode.workspace.workspaceFolders[0].uri, 'sample.kg');
    const doc = await vscode.workspace.openTextDocument(uri);
    await vscode.window.showTextDocument(doc);
    await ext.activate();
    assert.equal(doc.languageId, 'krygo');
    const commands = await vscode.commands.getCommands(true);
    for (const op of ['check', 'test', 'run', 'build']) assert.ok(commands.includes('krygo.' + op));
    const edits = await vscode.commands.executeCommand('vscode.executeFormatDocumentProvider',
        uri, { insertSpaces: true, tabSize: 4 });
    assert.ok(edits?.length, 'no formatting edits');
    const formatted = new vscode.WorkspaceEdit();
    formatted.set(uri, edits);
    await vscode.workspace.applyEdit(formatted);
    assert.ok(doc.getText().includes('    print("driver")'));
    const symbols = await vscode.commands.executeCommand('vscode.executeDocumentSymbolProvider', uri);
    assert.ok(symbols.some(s => s.name === 'main'));
    for (let i = 0; i < 100 && !vscode.languages.getDiagnostics(uri).length; i++) {
        await new Promise(resolve => setTimeout(resolve, 100));
    }
    assert.ok(vscode.languages.getDiagnostics(uri).some(d => d.code === 'E040'));
    const edit = new vscode.WorkspaceEdit();
    edit.replace(uri, new vscode.Range(doc.positionAt(0), doc.positionAt(doc.getText().length)),
        'import std::task\nfn main() uses Console { print("driver") }\n');
    await vscode.workspace.applyEdit(edit);
    for (let i = 0; i < 100 && vscode.languages.getDiagnostics(uri).length; i++) {
        await new Promise(resolve => setTimeout(resolve, 100));
    }
    assert.equal(vscode.languages.getDiagnostics(uri).length, 0);
    await doc.save();
    console.log('Krygo VSIX verified in VS Code');
};

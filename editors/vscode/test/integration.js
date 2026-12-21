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
    for (const op of ['check', 'test', 'run', 'build', 'dependencies', 'trace', 'timeline'])
        assert.ok(commands.includes('krygo.' + op));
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
        'import cup as c\nfn main() uses Console { print("🏁") print(c::score()) }\n');
    await vscode.workspace.applyEdit(edit);
    for (let i = 0; i < 100 && vscode.languages.getDiagnostics(uri).length; i++) {
        await new Promise(resolve => setTimeout(resolve, 100));
    }
    assert.equal(vscode.languages.getDiagnostics(uri).length, 0);
    const locations = await vscode.commands.executeCommand('vscode.executeDefinitionProvider',
        uri, doc.positionAt(doc.getText().indexOf('score') + 1));
    assert.ok(locations?.length, 'expected an imported definition in the unsaved buffer');
    const target = locations[0];
    assert.equal((target.uri || target.targetUri).path.split('/').pop(), 'cup.kg');
    const start = (target.range || target.targetSelectionRange).start;
    assert.equal(start.line, 1);
    assert.equal(start.character, 7);
    const call = doc.positionAt(doc.getText().indexOf('score') + 1);
    const hovers = await vscode.commands.executeCommand('vscode.executeHoverProvider', uri, call);
    assert.ok(hovers?.length, 'missing imported hover');
    const refs = await vscode.commands.executeCommand('vscode.executeReferenceProvider', uri, call);
    assert.ok(refs.some(x=>x.uri.path.endsWith('/sample.kg')), 'missing reference in the active buffer');
    const rename = await vscode.commands.executeCommand('vscode.executeDocumentRenameProvider', uri, call, 'points');
    assert.equal(rename.size, 2, 'rename should edit the declaration and use');
    const found = await vscode.commands.executeCommand('vscode.executeWorkspaceSymbolProvider', 'score');
    assert.ok(found.some(s => s.name === 'score' && s.location.uri.path.endsWith('/cup.kg')
        && s.location.range.start.character === 7), 'missing imported workspace symbol');
    await doc.save();
    const recording = vscode.Uri.joinPath(vscode.workspace.workspaceFolders[0].uri, 'sample.ktr');
    await vscode.workspace.fs.writeFile(recording, Buffer.from('krygo-trace 1\nout\t78\nend\t\n'));
    await vscode.commands.executeCommand('krygo.timeline', recording);
    const open = () => vscode.window.tabGroups.all.some(group =>
        group.tabs.some(tab => tab.label === 'Krygo Recording'));
    for (let i = 0; i < 50 && !open(); i++) await new Promise(resolve => setTimeout(resolve, 100));
    assert.ok(open(), 'missing recording timeline webview');
    console.log('Krygo VSIX verified in VS Code');
};

'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const { Adapter } = require('../debug');
const compiler = process.env.KRYGO_BIN || path.resolve(__dirname,
    '../../../target/debug/krygo' + (process.platform === 'win32' ? '.exe' : ''));

test('adapter drives a real replay across entry, breakpoint, locals and exit', { timeout: 90000 }, async t => {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'krygo dap '));
    const program = path.join(dir, 'example.kg');
    fs.writeFileSync(program, 'fn main() uses Console {\n    let driver=input()\n    print(driver)\n}\n');
    fs.writeFileSync(path.join(dir, 'demo.ktr'), 'krygo-trace 1\nin\t4a6fc3a36f\nout\t4a6fc3a36f\nend\t\n');
    const vscode = {
        workspace: { isTrusted: false, getConfiguration: () => ({ get: () => compiler }) },
        Uri: { file: name => name },
        EventEmitter: class {
            fire(message) { this.handle(message); }
            dispose() {}
        }
    };
    const adapter = new Adapter(vscode, { uri: { fsPath: dir } });
    t.after(() => { adapter.dispose(); fs.rmSync(dir, { recursive: true, force: true }); });
    const messages = [];
    const errors = [];
    let seq = 0;
    function send(command, args = {}) {
        adapter.handleMessage({ seq: ++seq, type: 'request', command, arguments: args });
        return messages.find(m => m.request_seq === seq);
    }
    const terminated = new Promise(resolve => {
        adapter.emitter.handle = message => {
            messages.push(message);
            if (message.event === 'output' && message.body.category === 'stderr') errors.push(message.body.output);
            if (message.event === 'terminated') resolve();
            if (message.event === 'stopped') {
                send('stackTrace');
                send('scopes', { frameId: 0 });
                send('variables', { variablesReference: 1 });
                send('continue');
            }
        };
    });
    const launch = { program, trace: 'demo.ktr' };
    assert.equal(send('launch', launch).success, false);
    vscode.workspace.isTrusted = true;
    send('initialize');
    send('launch', launch);
    send('setBreakpoints', { source: { path: program }, breakpoints: [{ line: 3 }] });
    send('configurationDone');
    await terminated;
    const responses = name => messages.filter(m => m.command === name).map(m => m.body);
    assert.equal(messages.find(m => m.event === 'exited').body.exitCode, 0, errors.join(''));
    assert.deepEqual(messages.filter(m => m.event === 'stopped').map(m => m.body.reason), ['entry', 'breakpoint']);
    assert.equal(responses('stackTrace')[1].stackFrames[0].line, 3);
    assert.equal(responses('variables')[1].variables[0].value, '"João"');
    assert.equal(require('../package.json').contributes.debuggers[0].type, 'krygo');
});

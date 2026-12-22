'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { invoke } = require('../core');
const { show, render } = require('../timeline');
const compiler = process.env.KRYGO_BIN || path.resolve(__dirname,
    '../../../target/debug/krygo' + (process.platform === 'win32' ? '.exe' : ''));

test('the timeline displays allowlisted metadata and pages without rendering values', async t => {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'krygo recording '));
    t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
    const file = path.join(dir, 'sensitive.ktr');
    const hex = Buffer.from('<script>alert("private")</script>').toString('hex');
    fs.writeFileSync(file, 'krygo-trace 1\n' + ('out\t' + hex + '\n').repeat(250) +
        'fs.read\t' + Buffer.from('1:x-private').toString('hex') + '\nend\t\n');
    const raw = await invoke(compiler, ['trace', 'timeline', file, '--json', '--limit', '2'], dir);
    const report = JSON.parse(raw);
    const html = render({ ...report, payload: 'private' });
    assert.ok(html.includes('251 events') && html.includes('1 recorded error'));
    assert.match(html, /Content-Security-Policy.*default-src 'none'/);
    assert.ok(!html.includes('private') && !html.includes(hex) && !html.includes('sensitive.ktr'));
    assert.throws(() => render({ ...report, redacted: false }), /Invalid redacted/);
    assert.throws(() => render({ ...report, errors: '<img>' }), /Invalid redacted/);
    report.timeline[0].kind = '<script>';
    assert.throws(() => render(report), /Invalid redacted/);

    let receive;
    const webview = { onDidReceiveMessage(fn) { receive = fn; } };
    const window = {
        createWebviewPanel(id, title, column, options) {
            assert.equal(id, 'krygo.timeline');
            assert.deepEqual(options.localResourceRoots, []);
            return { webview, onDidDispose() {} };
        },
        showErrorMessage(message) { assert.fail(message); }
    };
    await show({ window, ViewColumn: { Active: 1 } }, compiler, file);
    const first = webview.html;
    assert.match(first, /Events 1–250 of 251/);
    for (const from of ['1', 0, -1, null, 252, 3.14]) await receive({ from });
    assert.equal(webview.html, first);
    await receive({ from: 251 });
    assert.match(webview.html, /Events 251–251 of 251/);
    assert.ok(!webview.html.includes('private'));
});

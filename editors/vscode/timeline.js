'use strict';
const { randomBytes } = require('node:crypto');
const path = require('node:path');
const { invoke } = require('./core');

const PAGE = 250;
const tags = new Set([
    'in', 'out', 'clock', 'fs.read', 'fs.write', 'fs.create', 'fs.exists', 'env.get',
    'bytes.read', 'bytes.write', 'time.sleep', 'http.get', 'http.post', 'server.bind',
    'server.request', 'server.reply', 'server.cancelled', 'task.batch', 'task.item',
    'task.deadline', 'task.cancelled'
]);
const natural = n => Number.isSafeInteger(n) && n >= 0;
const counts = row => natural(row?.bytes) && natural(row.nested) && natural(row.errors);
const quantity = (n, label) => n + ' ' + label + (n === 1 ? '' : 's');

// Construct the document only from known tag names and integer metadata.
// The webview never receives a recording, an output value or a file name.
function render(report) {
    if (report?.format !== 'krygo-redacted' || report.version !== 1 || report.redacted !== true ||
        !counts(report) || !natural(report.events) || !Array.isArray(report.kinds) ||
        !Array.isArray(report.timeline) || report.timeline.length > PAGE ||
        !report.kinds.every(r => counts(r) && tags.has(r.kind) && natural(r.events)) ||
        !report.timeline.every(r => counts(r) && tags.has(r.kind) && natural(r.event) &&
            r.event > 0 && r.event <= report.events)) throw new Error('Invalid redacted timeline from Krygo');
    const { events, bytes, errors, nested, kinds, timeline } = report;
    const nonce = randomBytes(18).toString('base64');
    const start = timeline[0]?.event || 0;
    const end = timeline.at(-1)?.event || 0;
    const cells = row => `<td>${row.bytes}</td><td>${row.nested}</td>
        <td${row.errors ? ' class="error"' : ''}>${row.errors}</td>`;
    const bars = kinds.map(row => `<tr><th scope="row">${row.kind}</th>
        <td><progress max="${Math.max(1, events)}" value="${row.events}"
        aria-label="Share of events"></progress> ${row.events}</td>${cells(row)}</tr>`);
    const rows = timeline.map(row => `<tr><th scope="row">${row.event}</th>
        <td>${row.kind}</td>${cells(row)}</tr>`);
    return `<!doctype html>
<html lang="en"><head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'nonce-${nonce}'; script-src 'nonce-${nonce}'; form-action 'none'; base-uri 'none'">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Krygo recording timeline</title>
<style nonce="${nonce}">
    body{max-width:64rem;margin:auto;padding:1.5rem;color:var(--vscode-foreground)}
    h1{font-size:1.6em} h2{font-size:1.25em;margin-top:2em}
    table{border-collapse:collapse;width:100%;font-variant-numeric:tabular-nums}
    td,th{padding:.5em;text-align:right;border-bottom:1px solid var(--vscode-panel-border)}
    th:first-child,td:nth-child(2),th:nth-child(2){text-align:left}
    tbody th{font-weight:normal;font-family:var(--vscode-editor-font-family)}
    progress{accent-color:var(--vscode-progressBar-background);width:min(20vw,14rem)}
    tr:hover{background:var(--vscode-list-hoverBackground)}
    .error{font-weight:bold;color:var(--vscode-errorForeground)}
    nav{display:flex;align-items:center;gap:.6em;flex-wrap:wrap;margin:1em auto}
    input,button{font:inherit;border:1px solid var(--vscode-contrastBorder,transparent);padding:.4em .7em}
    input{background:var(--vscode-input-background);color:var(--vscode-input-foreground);width:7em}
    button{background:var(--vscode-button-background);color:var(--vscode-button-foreground);cursor:pointer}
    button:disabled{opacity:.5;cursor:default}
</style></head><body>
<h1>Recording timeline · Redacted</h1>
<p>${quantity(events, 'event')} · ${quantity(bytes, 'payload byte')} · ${quantity(nested, 'nested event')} · ${quantity(errors, 'recorded error')}</p>
<p>Values are hidden. Worker events and errors count toward their parent task item.</p>
<h2>All events by kind</h2>
<table><thead><tr><th>Kind</th><th>Events</th><th>Bytes</th><th>Nested</th><th>Errors</th></tr></thead>
<tbody>${bars.join('')}</tbody></table>
<h2>${events ? 'Events ' + start + '–' + end + ' of ' + events : 'Empty recording'}</h2>
<nav aria-label="Timeline pages">
    <button id="prev" ${start <= 1 ? 'disabled' : ''}>Previous</button>
    <button id="next" ${end >= events ? 'disabled' : ''}>Next</button>
    <label>Start at event <input id="start" type="number" required min="1" max="${events}" value="${start}"></label>
    <button id="jump" ${events ? '' : 'disabled'}>Go</button>
</nav>
<table><thead><tr><th>Event</th><th>Kind</th><th>Bytes</th><th>Nested</th><th>Errors</th></tr></thead>
<tbody>${rows.join('')}</tbody></table>
<script nonce="${nonce}">
    const vscode = acquireVsCodeApi();
    const field = document.getElementById("start");
    const go = from => vscode.postMessage({from});
    document.getElementById("prev").onclick = () => go(${Math.max(1, start - PAGE)});
    document.getElementById("next").onclick = () => go(${end + 1});
    const jump = () => { if (field.reportValidity()) go(field.valueAsNumber); };
    document.getElementById("jump").onclick = jump;
    field.onkeydown = e => { if (e.key === "Enter") jump(); };
</script>
</body></html>`;
}

async function show(vscode, compiler, file) {
    const load = async (start, signal) => {
        const raw = await invoke(compiler, ['trace', 'timeline', file, '--json', '--from',
            String(start), '--limit', String(PAGE)], path.dirname(file), undefined, signal);
        let report;
        try { report = JSON.parse(raw); }
        catch { throw new Error('Expected a redacted timeline from Krygo 1.3 or newer'); }
        if (start > 1 && report.events < start) throw new Error('The recording changed. Reopen its timeline.');
        return { html: render(report), total: report.events };
    };
    const first = await load(1);
    const panel = vscode.window.createWebviewPanel('krygo.timeline', 'Krygo Recording',
        vscode.ViewColumn.Active, { enableScripts: true, localResourceRoots: [] });
    let pending;
    let total = first.total;
    panel.onDidDispose(() => pending?.abort());
    panel.webview.onDidReceiveMessage(async message => {
        if (!natural(message?.from) || message.from < 1 || message.from > total) return;
        pending?.abort();
        pending = new AbortController();
        const { signal } = pending;
        try {
            const page = await load(message.from, signal);
            if (signal.aborted) return;
            total = page.total;
            panel.webview.html = page.html;
        } catch (error) {
            if (!signal.aborted) vscode.window.showErrorMessage(error.message);
        }
    });
    panel.webview.html = first.html;
}

module.exports = { show, render };

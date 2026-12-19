'use strict';

const { execFile } = require('node:child_process');

const modules = {
    task: ['spawn', 'join', 'map', 'batch', 'try_map'],
    http: ['get', 'post', 'serve', 'json', 'html', 'text'],
    json: ['parse', 'stringify', 'field', 'at', 'as_int', 'as_float', 'as_string', 'as_bool'],
    text: ['upper', 'lower', 'starts_with', 'ends_with', 'contains', 'replace', 'join', 'lines'],
    math: ['abs', 'min', 'max', 'clamp', 'sqrt'],
    fs: ['read', 'write', 'create', 'exists']
};

function completions(source, prefix) {
    const m = prefix.match(/\b([A-Za-z_]\w*)::\w*$/);
    if (!m) return [];
    if (m[1] === 'std') return Object.keys(modules);
    for (const [, name, alias] of source.matchAll(/^\s*import\s+std::(\w+)(?:\s+as\s+(\w+))?/gm)) {
        if (m[1] === (alias || name) && Object.hasOwn(modules, name)) return modules[name];
    }
    return [];
}

// Compiler offsets count Unicode scalars. VS Code offsets count UTF-16 code units.
function utf16(line, column) {
    return Array.from(line).slice(0, Math.max(0, column - 1)).join('').length;
}

function scalarColumn(line, character) {
    return Array.from(line.slice(0, character)).length + 1;
}

function invoke(binary, args, cwd, input, signal) {
    return new Promise((resolve, reject) => {
        const child = execFile(binary, args, {
            cwd, windowsHide: true, timeout: 15000, maxBuffer: 8 * 1024 * 1024, signal
        }, (err, stdout, stderr) => {
            if (args[0] === 'check' && stdout.trim()) {
                try { return resolve(JSON.parse(stdout)); }
                catch { return reject(new Error('Expected JSON from krygo check. Use Krygo 0.4 or newer.')); }
            }
            if (err) return reject(new Error(stderr.trim() || err.message));
            if (args[0] === 'definition' || (['symbols', 'tree'].includes(args[0]) && args.includes('--json'))) {
                try { return resolve(JSON.parse(stdout)); }
                catch { return reject(new Error('Expected JSON from krygo ' + args[0] + '. Use Krygo 0.9 or newer.')); }
            }
            resolve(stdout);
        });
        child.stdin.on('error', () => {}); // The exit callback reports early termination.
        child.stdin.end(input);
    });
}

module.exports = { completions, utf16, scalarColumn, invoke };

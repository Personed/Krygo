'use strict';
const path = require('node:path');

const { execFile } = require('node:child_process');

const modules = {
    task: ['spawn', 'join', 'map', 'batch', 'try_map', 'batch_timeout', 'batch_until', 'cancel', 'cancelled'],
    random: ['next', 'range'],
    regex: ['is_match', 'find'],
    csv: ['parse', 'stringify'],
    url: ['encode', 'decode', 'origin', 'path', 'query'],
    uuid: ['from_seed', 'parse'],
    testing: ['cases'],
    sync: ['join_all', 'cancel_all', 'cancel_and_join'],
    http: ['get', 'post', 'serve', 'serve_parallel', 'serve_keep_alive', 'serve_stream', 'json', 'html', 'text',
        'route', 'bearer', 'cancelled', 'shutdown'],
    env: ['get'],
    time: ['now_ms', 'sleep_ms', 'seconds', 'minutes', 'iso8601'],
    path: ['join', 'normalize', 'parent', 'file_name', 'extension'],
    bytes: ['read', 'write', 'length'],
    encoding: ['to_hex', 'from_hex', 'to_base64', 'from_base64', 'to_utf8', 'from_utf8'],
    log: ['info', 'warn', 'error'],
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

// Only give a compiler the open files under its own project directory.
// Prefix lengths count UTF-8 bytes, independently of editor UTF-16 offsets.
function snapshot(binary, args, file, source, buffers, signal) {
    const cwd=path.dirname(file);
    const frame=s=>Buffer.byteLength(s)+':'+s;
    const extra=[];
    for (const [name,text] of buffers) {
        const relative=path.relative(cwd,name);
        if (!relative || !name.endsWith('.kg') || relative.startsWith('..'+path.sep) ||
            path.isAbsolute(relative)) continue;
        extra.push(frame(name), frame(text));
    }
    if (!extra.length || !args.includes('--stdin') || args[0]==='fmt')
        return invoke(binary,args,cwd,source,signal);
    return invoke(binary,args.map(a=>a==='--stdin'?'--buffers':a),cwd,frame(source)+extra.join(''),signal);
}
module.exports = { snapshot, modules, completions, utf16, scalarColumn, invoke };

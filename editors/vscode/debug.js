'use strict';

// One session owns one offline replay. No shell, listener or application grants.
const { spawn } = require('node:child_process');
const path = require('node:path');
const { createInterface } = require('node:readline');

const decode = text => Buffer.from(text, 'hex').toString('utf8');
const normalize = file => process.platform === 'win32' ? path.resolve(file).toLowerCase() : path.resolve(file);

class Adapter {
    constructor(vscode, folder, start = spawn) {
        this.vscode = vscode;
        this.folder = folder;
        this.start = start;
        this.emitter = new vscode.EventEmitter();
        this.onDidSendMessage = this.emitter.event;
        this.seq = 0;
        this.lines = new Map();
        this.frames = [];
        this.pending = [];
    }

    send(message) { this.emitter.fire({ seq: ++this.seq, ...message }); }
    event(event, body = {}) { this.send({ type: 'event', event, body }); }
    output(category, output) { this.event('output', { category, output }); }

    handleMessage(request) {
        if (request.type !== 'request') return;
        const { command, arguments: args = {} } = request;
        const reply = (body = {}, message) => this.send({
            type: 'response', command, request_seq: request.seq, success: !message, message, body
        });
        switch (command) {
        case 'initialize':
            reply({ supportsConfigurationDoneRequest: true, supportsTerminateRequest: true });
            this.event('initialized');
            break;
        case 'launch':
            if (!this.vscode.workspace.isTrusted) return reply({}, 'Trust this workspace before replay.');
            if (!args.program || !args.trace) return reply({}, 'Specify a program and trace.');
            this.config = args;
            reply();
            this.launch();
            break;
        case 'configurationDone':
            this.configured = true;
            reply();
            this.launch();
            break;
        case 'setBreakpoints': {
            const points = args.breakpoints || [];
            const file = args.source?.path;
            if (file) this.lines.set(normalize(file), new Set(points.map(p => p.line)));
            reply({ breakpoints: points.map(({ line }) => ({ verified: !!file, line })) });
            break;
        }
        case 'threads': reply({ threads: [{ id: 1, name: 'Replay' }] }); break;
        case 'stackTrace': {
            const first = args.startFrame || 0;
            reply({ stackFrames: this.frames.slice(first, args.levels ? first + args.levels : undefined)
                .map(({ locals, ...frame }) => frame), totalFrames: this.frames.length });
            break;
        }
        case 'scopes':
            reply({ scopes: [{ name: 'Locals', variablesReference: args.frameId + 1, expensive: false }] });
            break;
        case 'variables':
            reply({ variables: this.frames[args.variablesReference - 1]?.locals || [] });
            break;
        case 'stepIn': case 'next': case 'continue':
            if (!this.paused) return reply({}, 'Replay is not paused.');
            this.paused = false;
            reply({ allThreadsContinued: true });
            this.advance(command !== 'continue');
            break;
        case 'disconnect': case 'terminate':
            reply();
            this.close();
            break;
        default: reply({}, 'Unsupported replay command');
        }
    }

    launch() {
        if (!this.configured || !this.config || this.child || this.ended) return;
        const cwd = this.folder?.uri.fsPath || process.cwd();
        const program = path.resolve(cwd, this.config.program);
        const trace = path.resolve(cwd, this.config.trace);
        const exe = this.vscode.workspace.getConfiguration('krygo', this.vscode.Uri.file(program))
            .get('compilerPath', 'krygo');
        this.reason = this.config.stopOnEntry === false ? undefined : 'entry';
        const args = ['replay', program, trace, '--debug', '--protocol'];
        if (this.config.compare) args.push('--diff', path.resolve(cwd, this.config.compare));
        if (this.config.checkpoint) args.push('--resume', path.resolve(cwd, this.config.checkpoint));
        if (Number.isSafeInteger(this.config.event) && this.config.event > 0) {
            args.push('--break', String(this.config.event));
        }
        if (args.length > 5) this.reason = 'breakpoint';
        const child = this.child = this.start(exe, args, { cwd: path.dirname(program), windowsHide: true });
        child.stdout.setEncoding('utf8').on('data', text => this.output('stdout', text));
        const errors = createInterface({ input: child.stderr, crlfDelay: Infinity });
        errors.on('line', line => this.parse(line));
        child.stdin.on('error', () => {}); // A failed compilation may already have closed stdin.
        child.on('error', error => { this.output('stderr', error.message + '\n'); this.finish(1); });
        child.on('close', code => this.finish(code ?? 1));
    }

    parse(line) {
        const [tag, index, name, data, row, column] = line.split('\t');
        if (tag === '@frame' && data && row && column) {
            const file = decode(data);
            this.pending[Number(index)] = { id: Number(index), name, source: { name: path.basename(file), path: file },
                line: Math.max(1, Number(row)), column: Math.max(1, Number(column)), locals: [] };
        } else if (tag === '@local' && this.pending[index]) {
            this.pending[index].locals.push({ name, value: decode(data), variablesReference: 0 });
        } else if (tag === '@stop') {
            this.frames = this.pending;
            this.pending = [];
            const top = this.frames[0];
            const hit = top && this.lines.get(normalize(top.source.path))?.has(top.line);
            if (!hit && !this.reason) return this.advance(false);
            this.paused = true;
            this.event('stopped', { threadId: 1, reason: hit ? 'breakpoint' : this.reason,
                description: 'Event ' + index + ' · ' + name, allThreadsStopped: true });
        } else {
            this.output('stderr', line + '\n');
        }
    }

    advance(step) {
        this.reason = step ? 'step' : undefined;
        const checkLines = [...this.lines.values()].some(points => points.size);
        this.child.stdin.write(step || checkLines ? 's\n' : 'c\n');
    }

    finish(exitCode) {
        if (this.ended) return;
        this.ended = true;
        this.event('exited', { exitCode });
        this.event('terminated');
    }

    close() {
        if (this.ended) return;
        if (this.child) {
            this.child.stdin.end('q\n');
            if (!this.paused) this.child.kill();
        }
        this.finish(0);
    }

    dispose() { this.close(); this.emitter.dispose(); }
}

function register(vscode, context) {
    context.subscriptions.push(vscode.debug.registerDebugAdapterDescriptorFactory('krygo', {
        createDebugAdapterDescriptor: session =>
            new vscode.DebugAdapterInlineImplementation(new Adapter(vscode, session.workspaceFolder))
    }));
}

module.exports = { Adapter, register };

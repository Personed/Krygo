'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const { invoke, completions, utf16, scalarColumn } = require('../core');
const compiler = process.env.KRYGO_BIN || path.resolve(__dirname,
    '../../../target/debug/krygo' + (process.platform === 'win32' ? '.exe' : ''));

test('manifest, syntax, snippets and command contributions', async () => {
    const extension = require('../package.json');
    const c = extension.contributes;
    const version = await invoke(compiler, ['--version'], __dirname);
    assert.equal(version.trim(), `krygo ${extension.version}`);
    assert.deepEqual(c.languages[0].extensions, ['.kg']);
    assert.equal(require('../syntaxes/krygo.tmLanguage.json').scopeName, c.grammars[0].scopeName);
    assert.deepEqual(require('../language-configuration.json').comments, { lineComment: '//' });
    assert.ok(Object.keys(require('../snippets/krygo.json')).length >= 5);
    assert.equal(c.commands.length, 4);
    const setting = c.configuration.properties['krygo.target'];
    assert.deepEqual(setting.enum, ['rust', 'native', 'host', 'elf', 'pe', 'macho', 'wasm']);
    assert.equal(setting.default, 'rust');
});

test('completion uses local imports and diagnostics use UTF-16 offsets', () => {
    assert.ok(completions('', 'import std::').includes('task'));
    assert.ok(completions('import std::task as t', 'let list = t::').includes('map'));
    assert.deepEqual(completions('import std::task as t', 'task::'), []);
    assert.equal(utf16('Olá 🚀a', 6), 6);
    assert.equal(scalarColumn('Olá 🚀a', 6), 6);
    assert.ok(completions('import std::task as t', 't::try').includes('try_map'));
});

test('format and check an unsaved buffer via the real CLI', async () => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'krygo editor '));
    try {
        const file = path.join(tmp, 'file name.kg');
        const check = source => invoke(compiler, ['check', '--json', '--stdin', file], tmp, source);
        const source = 'fn main(){ print("José") }';
        const result = await check(source);
        assert.equal(result.code, 'E040');
        assert.equal(result.file, file);
        assert.equal(result.column, 12);
        assert.deepEqual(await check(source.replace('main()', 'main() uses Console')), { ok: true });
        assert.equal(await invoke(compiler, ['fmt', '--stdin'], tmp, source),
            'fn main() {\n    print("José")\n}\n');
        await assert.rejects(invoke(compiler, ['fmt', '--stdin'], tmp, 'fn '), /E012/);
        assert.equal(fs.existsSync(file), false);
    } finally {
        fs.rmSync(tmp, { recursive: true, force: true });
    }
});

test('jump to an imported declaration through the real compiler', async () => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'krygo definition '));
    try {
        const file = path.join(tmp, 'main.kg');
        const cup = path.join(tmp, 'cup.kg');
        fs.writeFileSync(cup, '// 🏁\npub fn score() -> Int {return 25}\nfn secret(){}\n');
        const line = 'fn main() uses Console {print("🏁") print(c::score())}';
        const lookup = (word, input = line) => invoke(compiler, ['definition', file, '2',
            String(scalarColumn(input, input.indexOf(word))), '--stdin'], tmp, 'import cup as c\n' + input);
        assert.deepEqual(await lookup('score'), { file: cup, line: 2, column: 8 });
        assert.equal(await lookup('🏁'), null);
        await assert.rejects(lookup('secret', line.replace('score', 'secret')), /E082/);
        assert.equal(fs.existsSync(file), false);
    } finally {
        fs.rmSync(tmp, { recursive: true, force: true });
    }
});

'use strict';
// Test the contents unpacked from the VSIX, with the real extension host.
const { runTests } = require('@vscode/test-electron');
const path = require('node:path');
const fs = require('node:fs');
const os = require('node:os');
const workspace = fs.mkdtempSync(path.join(os.tmpdir(), 'krygo-vscode-'));
fs.writeFileSync(path.join(workspace, 'sample.kg'), 'import std::task\nfn main(){print("driver")}');
fs.writeFileSync(path.join(workspace, 'cup.kg'), '// Library\npub fn score() -> Int { return 42 }\n');
runTests({
    extensionDevelopmentPath: path.resolve(process.argv[2] || path.join(__dirname, '..')),
    extensionTestsPath: require.resolve('./integration'),
    launchArgs: [workspace, '--disable-extensions', '--disable-workspace-trust', '--disable-gpu', '--no-sandbox']
}).catch(error => {
    console.error(error);
    process.exitCode = 1;
}).finally(() => fs.rmSync(workspace, { recursive: true, force: true }));

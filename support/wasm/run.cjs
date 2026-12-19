'use strict';
// Minimal host for Krygo console modules. Pure libraries can be instantiated
// directly with WebAssembly.instantiate(bytes) in a browser or another host.
const fs = require('node:fs');

try {
    const moduleBytes = fs.readFileSync(process.argv[2]);
    const compiled = new WebAssembly.Module(moduleBytes);
    const instance = new WebAssembly.Instance(compiled, {
        krygo: {
            write(offset, length) {
                const bytes = new Uint8Array(instance.exports.memory.buffer, offset, length);
                process.stdout.write(Buffer.from(bytes));
            },
            integer(value) {
                process.stdout.write(value.toString());
            }
        }
    });
    instance.exports.main();
} catch (error) {
    console.error('krygo: WebAssembly execution failed: ' + error.message);
    process.exitCode = 1;
}

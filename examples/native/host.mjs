import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';

const bytes = await readFile(process.argv[2] || 'cup.wasm');
const { instance, module } = await WebAssembly.instantiate(bytes);
assert.deepEqual(WebAssembly.Module.imports(module), []);
assert.deepEqual(Object.keys(instance.exports), ['cup_total']);
const points = instance.exports.cup_total(1n, 2n, 1n);
assert.equal(points, 68n);
console.log(points.toString());

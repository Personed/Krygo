// Compare checked arithmetic with independent, unbounded BigInt results.
import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';

const bytes = await readFile(process.argv[2]);
assert.equal(WebAssembly.validate(bytes), true);
const { instance } = await WebAssembly.instantiate(bytes);
const min = -(1n << 63n);
const max = -min - 1n;
const values = [min, min + 1n, -4294967296n, -128n, -7n, -1n, 0n, 1n, 2n, 123n,
    2147483648n, 4294967296n, max - 1n, max];
let checked = 0;
for (const a of values) {
    for (const b of values) {
        const expected = {
            plus: a + b, minus: a - b, product: a * b,
            quotient: b === 0n ? null : a / b,
            remainder: b === 0n || (a === min && b === -1n) ? null : a % b,
            less: BigInt(a < b)
        };
        for (const [op, result] of Object.entries(expected)) {
            const run = () => instance.exports[op](a, b);
            if (result === null || result < min || result > max) {
                assert.throws(run, WebAssembly.RuntimeError, op);
            } else {
                assert.equal(run(), result, op);
            }
            checked++;
        }
    }
}
assert.equal(instance.exports.negate(12n), 0n);
assert.equal(instance.exports.negate(0n), 1n);
console.log(checked + ' WebAssembly input/operation pairs verified');

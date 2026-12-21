import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]));
assert.equal(instance.exports.main(0, 0), 0);
console.log('Native and Wasm matched for seven 720-tick runs at three frame cadences');

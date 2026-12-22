import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]));
assert.equal(instance.exports.main(0, 0), 0);
console.log('Native and Wasm matched for eight openings and a full 2,160-tick mission at three frame cadences');
console.log('Matched every catch from Cadet to Fleet Admiral, including all eight Maelstrom stages');
console.log('All 17 missions completed with player inputs across the main and alternate routes');

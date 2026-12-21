// The packager ships Brotli and gzip variants alongside the checked resources.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { brotliDecompressSync, gunzipSync } from 'node:zlib';

const root = process.argv[2];
let checked = 0;
for (const file of readdirSync(root, { recursive: true })) {
    const raw = file.replace(/\.(br|gz)$/, '');
    if (raw === file) continue;
    const unpack = file.endsWith('.br') ? brotliDecompressSync : gunzipSync;
    const source = readFileSync(join(root, raw));
    const data = unpack(readFileSync(join(root, file)), { maxOutputLength: source.length });
    assert.ok(source.equals(data), `Compressed resource differs from ${raw}`);
    checked++;
}
console.log(`Verified ${checked} compressed resources`);

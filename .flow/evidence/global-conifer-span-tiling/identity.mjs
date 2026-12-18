// Run after npm run build. Use the same seed-42 surface, foliage,
// structure and organ typed array digest as the rosemary study.
import { strict as assert } from 'node:assert';
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';

const baseline = readFileSync(new URL('unaffected.sha256', import.meta.url), 'utf8').trim().split('\n');
const actual = execFileSync(process.execPath, [
  '.flow/evidence/fused-tubular-and-bilateral-corolla/wasm.mjs',
  'dist/telperion.js', 'dist/telperion.wasm',
], { encoding: 'utf8' }).trim().split('\n');
assert.equal(baseline.length, 10);
assert.deepEqual(actual.filter(line => !/^(norway-spruce|scots-pine) /.test(line)), baseline);
console.log('All ten unaffected outputs match 2a732be9d');

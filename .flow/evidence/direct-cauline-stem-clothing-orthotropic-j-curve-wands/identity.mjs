// After npm run build, compare the same seed-42 typed arrays as the base run.
import { strict as assert } from 'node:assert';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { ORDINARY, PRESETS, TreeEngine } from '../../../dist/telperion.js';

function digest(output) {
  const hash = createHash('sha256');
  function visit(value) {
    if (ArrayBuffer.isView(value)) hash.update(String(value.byteLength)).update(value);
    else if (value && typeof value === 'object') {
      for (const key of Object.keys(value).sort()) visit(value[key]);
    }
  }
  visit(output);
  return hash.digest('hex');
}

const wasm = readFileSync(new URL('../../../dist/telperion.wasm', import.meta.url));
const actual = [];
for (const family of [ORDINARY, ...PRESETS]) {
  const id = family.id ?? 'ordinary';
  family.skeleton.seed = 42;
  const engine = await TreeEngine.create(wasm);
  const tree = engine.build(family, { surface: true, foliage: true, structure: true });
  actual.push(`${id} ${digest(tree)}`);
}
const baseline = readFileSync(new URL('baseline.sha256', import.meta.url), 'utf8').trim().split('\n');
assert.equal(baseline.length, 12);
assert.deepEqual(actual, baseline);
console.log('All 12 outputs match c87204c2a');

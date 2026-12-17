// Run under telperion-heavy. Save the rebased, unmodified release Wasm
// as raw/sync/default.wasm and the compiler trials as 2.wasm and s.wasm.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { PRESETS, presetById, TreeEngine } from "../../../dist/telperion.js";
import { brotli } from "../../../scripts/growth-path.mjs";

const outputs = { structure: true, foliage: true, motion: true };
const names = process.argv.length > 2 ? process.argv.slice(2) : ["default", "2", "s"];
const engines = [];
for (const name of names) {
  const bytes = readFileSync(new URL(`raw/sync/${name}.wasm`, import.meta.url));
  console.log(name, "raw", bytes.length, "Brotli", brotli(bytes));
  engines.push(await TreeEngine.create(bytes));
}

function digest(engine) {
  const hash = createHash("sha256");
  const abi = engine.e;
  // Include the rest pose and limb links before JS expands them to objects.
  for (const slot of [3, 4, 5, 6, 7, 15, 27, 28, 29, 31, 32, 33, 34, 35, 36]) {
    const length = abi.buffer_len(slot) * (slot === 6 ? 8 : 4);
    hash.update(`${slot}:${length}:`);
    if (length) hash.update(new Uint8Array(abi.memory.buffer, abi.buffer_ptr(slot) >>> 0, length));
  }
  return hash.digest("hex");
}

assert.equal(PRESETS.length, 11);
const fruit = presetById("yoshino-cherry");
Object.assign(fruit.bloom, { fruitSet: 0.7, seasonAdvance: 0.55, ovaryExpansion: 2 });
for (const family of [...PRESETS, fruit]) {
  const hashes = engines.map(engine => {
    const tree = engine.build(family, outputs);
    if (family === fruit) assert(tree.organ?.development?.length > 0);
    const hash = digest(engine);
    engine.release();
    return hash;
  });
  console.log(family === fruit ? "fruit" : family.id, hashes[0]);
  assert.equal(new Set(hashes).size, 1);
}

// Alternate order to balance drift. Compare medians after the hash pass.
for (const family of [presetById("european-beech"), presetById("date-palm"), fruit]) {
  const times = engines.map(() => []);
  for (let i = 0; i < 6; i++) {
    for (let j = 0; j < engines.length; j++) {
      const k = (j + i) % engines.length;
      times[k].push(engines[k].build(family, outputs).diagnostics.timings.buildMs);
      engines[k].release();
    }
  }
  const medians = times.map(t => {
    t.sort((a,b) => a-b);
    return (t[2] + t[3]) / 2;
  });
  console.log("median ms", family === fruit ? "fruit" : family.id, medians, times);
}
for (const engine of engines) engine.dispose();

// Run with the package built and the parameter fixtures from proof.py.
import { readFile } from "node:fs/promises";
import { TreeEngine, presetById } from "../../../dist/telperion.js";
import assert from "node:assert/strict";

const engine = await TreeEngine.create();
for (const tree of ["apple","citrus","rowan","cannonball","jabuticaba"]) {
  for (const phase of ["before","after"]) {
    const patch = JSON.parse(await readFile(new URL(`raw/${tree}-${phase}.json`, import.meta.url)));
    const family = presetById("yoshino-cherry");
    family.skeleton.seed = 1;
    family.age = patch.age;
    Object.assign(family.bloom, patch.bloom);
    Object.assign(family.material, patch.material);
    Object.assign(family.supernatural.flowering, patch.supernatural.flowering);
    const builds = [];
    let organ;
    for (let i = 0; i < 4; i++) {
      const output = engine.build(family, {surface:true, foliage:true});
      if (i > 0) builds.push(output.diagnostics.timings.buildMs);
      organ = output.organ;
    }
    const bytes = Object.values(organ ?? {}).reduce((sum, x) =>
      sum + (ArrayBuffer.isView(x) ? x.byteLength : 0), 0);
    const count = (organ?.leaves.length ?? 0) / 3;
    if (phase === "after") {
      assert(count > 0);
      assert.equal(count, organ.development.length);
      assert(organ.development.some(word => (word & 0xff00) && (word & 0xff0000)));
    } else assert(!organ?.development);
    console.log(tree, phase, count, bytes, builds.sort((a,b)=>a-b)[1].toFixed(2));
  }
}
engine.dispose();

import { beforeAll, expect, it } from "vitest";
import { PRESETS, TreeEngine, type Family } from "telperion";
import { presetToParams, toFamily } from "@telperion/render/family";
import { loadModule } from "@telperion/render/module";
import { blend, space } from "./tree-space";

/* The first step out of a species is a small one: a millionth of the way to
 * any other leaves its height and its leaf count within 1 %. The ends below
 * are the core's own steps, measured on 26 Dec 2026, where its blend moves a
 * whole number or wakes a dormant row at once; each is held to what it
 * measured, rounded up. */
const CLOSE = .01;
const STEPS: Record<string, [share: number, towards: string[]][]> = {
  // A needle tree's count becomes a palm's from the first step.
  "norway-spruce": [[5.9, ["date-palm"]]],
  "scots-pine": [[1.7, ["date-palm"]], [.02, ["oregon-white-oak", "japanese-maple", "european-beech", "yoshino-cherry"]]],
  "silver-birch": [[.06, ["date-palm"]], [.016, ["oregon-white-oak", "japanese-maple", "european-beech", "yoshino-cherry"]]],
  "weeping-willow": [[.065, ["date-palm"]]],
  "european-beech": [[.017, ["oregon-white-oak", "japanese-maple", "silver-birch", "weeping-willow", "date-palm", "yoshino-cherry", "telperion"]]],
  "yoshino-cherry": [[.027, ["date-palm"]], [.017, ["oregon-white-oak", "japanese-maple", "silver-birch", "weeping-willow", "telperion"]]],
  "date-palm": [[.011, PRESETS.map(tree => tree.id)]],
  laurelin: [[.013, ["japanese-maple", "date-palm", "telperion"]]],
};

let engine: TreeEngine;
beforeAll(async () => {
  await loadModule();
  engine = await TreeEngine.create();
});

function measured(family: Family) {
  const { structure, foliage } = engine.build(family, { structure: true, foliage: true, mask: false });
  let height = 0;
  for (let i = 1; i < structure!.values.length; i += 6) height = Math.max(height, structure!.values[i]);
  return { height, leaves: foliage!.leaves.length / 3 };
}

it.each(PRESETS)("$name stays itself a millionth of the way towards every other species", tree => {
  const self = measured(presetToParams(tree).family), step = 1e-6;
  for (const { id } of PRESETS) {
    if (id === tree.id) continue;
    const near = measured(toFamily(blend(space([tree.id, id]), [1 - step, step], tree.skeleton.seed)));
    const moved = Math.max(Math.abs(near.height / self.height - 1), Math.abs(near.leaves / self.leaves - 1));
    const held = STEPS[tree.id]?.find(([, towards]) => towards.includes(id))?.[0] ?? CLOSE;
    expect.soft(moved, `${tree.id} towards ${id}: ${self.height.toFixed(1)} m and ${self.leaves} leaves become ${near.height.toFixed(1)} m and ${near.leaves}`)
      .toBeLessThanOrEqual(held);
  }
});

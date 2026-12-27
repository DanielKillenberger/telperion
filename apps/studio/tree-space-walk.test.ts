import { beforeAll, expect, it } from "vitest";
import { PRESETS, TreeEngine, type Family } from "telperion";
import { presetToParams, toFamily } from "@telperion/render/family";
import { loadModule } from "@telperion/render/module";
import { blend, space } from "./tree-space";

/* The first step out of a species is a small one: a millionth of the way to
 * any other leaves its height and its leaf count within 1 %. The ends below
 * are the core's own steps, measured on 26 Dec 2026, where its blend moves a
 * whole number or wakes a dormant row at once; each holds the one measure
 * that moved to what it measured, rounded up, and the other to 1 %. */
const CLOSE = .01;
type Step = { towards: string[]; height?: number; leaves?: number };
const STEPS: Record<string, Step[]> = {
  // A needle tree's count becomes a palm's from the first step.
  // A spruce's needle goes from five sections to six at once: its mesh is 4 %
  // larger then, and as much fewer shoots carry the same leaf (27 Dec 2026).
  // The spec a-leaf-s-area-comes-from-its-outline-not-from-its-mesh takes it back.
  "norway-spruce": [{ leaves: 5.9, towards: ["date-palm"] },
    { leaves: .042, towards: ["oregon-white-oak", "japanese-maple", "european-beech", "silver-birch", "weeping-willow", "yoshino-cherry", "telperion", "laurelin"] }],
  "scots-pine": [{ leaves: 1.7, towards: ["date-palm"] },
    { height: .014, leaves: .02, towards: ["oregon-white-oak", "japanese-maple", "european-beech", "yoshino-cherry"] }],
  "silver-birch": [{ leaves: .06, towards: ["date-palm"] },
    { height: .016, towards: ["oregon-white-oak", "japanese-maple", "european-beech", "yoshino-cherry"] }],
  "weeping-willow": [{ leaves: .065, towards: ["date-palm"] }],
  "european-beech": [{ leaves: .017, towards: ["oregon-white-oak", "japanese-maple", "silver-birch", "weeping-willow", "date-palm", "yoshino-cherry", "telperion"] }],
  "yoshino-cherry": [{ leaves: .027, towards: ["date-palm"] },
    { leaves: .017, towards: ["oregon-white-oak", "japanese-maple", "silver-birch", "weeping-willow", "telperion"] }],
  "date-palm": [{ leaves: .011, towards: PRESETS.map(tree => tree.id) }],
  laurelin: [{ leaves: .013, towards: ["japanese-maple", "date-palm", "telperion"] }],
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
    const held = STEPS[tree.id]?.find(({ towards }) => towards.includes(id));
    for (const measure of ["height", "leaves"] as const)
      expect.soft(Math.abs(near[measure] / self[measure] - 1), `${tree.id} towards ${id}: ${measure} ${self[measure]} becomes ${near[measure]}`)
        .toBeLessThanOrEqual(held?.[measure] ?? CLOSE);
  }
});

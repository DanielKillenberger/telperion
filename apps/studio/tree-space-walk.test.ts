import { beforeAll, expect, it } from "vitest";
import { PRESETS, TreeEngine, type Family } from "telperion";
import { presetToParams, toFamily } from "@telperion/render/family";
import { loadModule } from "@telperion/render/module";
import { blend, space } from "./tree-space";

/* The first step out of a species is a small one: a millionth of the way to
 * any other leaves its height and its leaf count within 1 %. The ends below
 * are the core's own steps, measured on 27 Dec 2026, where its blend moves a
 * whole number or wakes a dormant row at once; each holds the one measure
 * that moved to what it measured, rounded up, and the other to 1 %.
 * Which tree steps how far is chance of its seed: when trees lost their
 * hidden rules, 34 % of 1,200 walks of seeds 1 to 12 stepped over 1 % in
 * leaves, 33 % before, and .0089 on average, .0090 before. */
const CLOSE = .01;
type Step = { towards: string[]; height?: number; leaves?: number };
const STEPS: Record<string, Step[]> = {
  // A needle tree's count becomes a palm's from the first step.
  // A spruce's needle goes from five sections to six at once: its mesh is 4 %
  // larger then, and as much fewer shoots carry the same leaf (27 Dec 2026).
  // The spec a-leaf-s-area-comes-from-its-outline-not-from-its-mesh takes it back.
  "norway-spruce": [{ leaves: 3.5, towards: ["date-palm"] },
    { leaves: .043, towards: ["oregon-white-oak", "japanese-maple", "european-beech", "silver-birch", "weeping-willow", "yoshino-cherry", "telperion", "laurelin"] }],
  "scots-pine": [{ leaves: 1.7, towards: ["date-palm"] },
    { leaves: .015, towards: ["oregon-white-oak", "japanese-maple", "european-beech", "yoshino-cherry"] }],
  "silver-birch": [{ leaves: .06, towards: ["date-palm"] },
    { height: .015, towards: ["oregon-white-oak", "japanese-maple", "european-beech", "yoshino-cherry"] }],
  "weeping-willow": [{ leaves: .052, towards: ["date-palm"] }],
  "european-beech": [{ leaves: .019, towards: ["date-palm"] },
    { leaves: .016, towards: ["oregon-white-oak", "japanese-maple", "silver-birch", "weeping-willow", "yoshino-cherry", "telperion"] }],
  "yoshino-cherry": [{ leaves: .02, towards: ["scots-pine"] }, { leaves: .015, towards: ["norway-spruce"] }],
  "date-palm": [{ leaves: .011, towards: PRESETS.map(tree => tree.id) }],
  telperion: [{ height: .015, leaves: .02, towards: ["oregon-white-oak", "japanese-maple", "yoshino-cherry"] },
    { height: .012, towards: ["european-beech"] }],
  laurelin: [{ leaves: .023, towards: ["date-palm"] }, { leaves: .017, towards: ["weeping-willow"] },
    { leaves: .014, towards: ["oregon-white-oak", "japanese-maple", "silver-birch", "yoshino-cherry"] }],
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

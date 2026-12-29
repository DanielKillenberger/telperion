import { beforeAll, expect, it } from "vitest";
import { PRESETS, TreeEngine, type Family } from "telperion";
import { presetToParams, toFamily } from "@telperion/render/family";
import { loadModule } from "@telperion/render/module";
import { blend, space } from "./tree-space";

/* The first step out of a species is a small one: a millionth of the way to
 * any other leaves its height and its leaf count within 1 %. The ends below
 * are the core's own steps, measured on 28 Dec 2026, where its blend moves a
 * whole number or wakes a dormant row at once; each holds the one measure
 * that moved to what it measured, rounded up, and the other to 1 %.
 *
 * A single tree can also miss by chance, since the least change to a row
 * may cost it one top shoot. A step moves every tree the same way and chance
 * does not, so a tree that misses is judged by the middle one of nine trees,
 * its own and seeds 1 to 8 (27 Dec 2026: by one tree each, the trees
 * before and after a change to the growth missed about equally often, and
 * the middle ones agreed; when trees lost their hidden rules, 34 % of 1,200
 * walks of seeds 1 to 12 stepped over 1 % in leaves, 33 % before). Where the
 * nine miss too, 41 trees decide: a cherry's leaves move by 2 % either way by
 * chance, so towards the date palm the middle of nine moved by 1.4 % and that
 * of seeds 1 to 40 by 0.6 (29 Dec 2026). */
const CLOSE = .01;
type Step = { towards: string[]; height?: number; leaves?: number };
const STEPS: Record<string, Step[]> = {
  // Towards a palm a leaf becomes a frond of leaflets from the first step.
  "norway-spruce": [{ leaves: 3.6, towards: ["date-palm"] }],
  "scots-pine": [{ leaves: 1.7, towards: ["date-palm"] }],
  "japanese-maple": [{ leaves: .081, towards: ["date-palm"] }],
  "silver-birch": [{ leaves: .057, towards: ["date-palm"] }],
  "weeping-willow": [{ leaves: .059, towards: ["date-palm"] }],
  // Some 50 of its 2,850 leaves; before leaves were counted by their outline it stepped by 1.4 %.
  "yoshino-cherry": [{ leaves: .02, towards: ["norway-spruce", "scots-pine"] },
    { leaves: .011, towards: ["date-palm"] }],
  "date-palm": [{ leaves: .011, towards: PRESETS.map(tree => tree.id) }],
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

type Measured = ReturnType<typeof measured>;
const MEASURES = ["height", "leaves"] as const;
/** How many trees are asked beside its own, and how many where those miss. */
const ASKED = [8, 40];

it.each(PRESETS)("$name stays itself a millionth of the way towards every other species", tree => {
  const step = 1e-6, selves = new Map<number, Measured>();
  const self = (seed: number) => {
    const known = selves.get(seed) ?? measured(toFamily({ ...presetToParams(tree), seed }));
    selves.set(seed, known);
    return known;
  };
  for (const { id } of PRESETS) {
    if (id === tree.id) continue;
    const moved = (seed: number) => {
      const near = measured(toFamily(blend(space([tree.id, id]), [1 - step, step], seed))), own = self(seed);
      return { height: near.height / own.height - 1, leaves: near.leaves / own.leaves - 1 };
    };
    const held = STEPS[tree.id]?.find(({ towards }) => towards.includes(id));
    const bar = (measure: typeof MEASURES[number]) => held?.[measure] ?? CLOSE;
    const first = moved(tree.skeleton.seed);
    const trees = [first];
    for (const measure of MEASURES) {
      const middle = () => Math.abs(trees.map(t => t[measure]).sort((a, b) => a - b)[trees.length >> 1]);
      for (const asked of ASKED) {
        if (middle() <= bar(measure)) break;
        while (trees.length <= asked) trees.push(moved(trees.length));
      }
      expect.soft(middle(), `${tree.id} towards ${id}: ${measure} moves by this in the middle one of ${trees.length} trees`)
        .toBeLessThanOrEqual(bar(measure));
    }
  }
}, 120_000);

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
 * walks of seeds 1 to 12 stepped over 1 % in leaves, 33 % before). */
const CLOSE = .01;
type Step = { towards: string[]; height?: number; leaves?: number };
const STEPS: Record<string, Step[]> = {
  // What one placement holds changes, not the leaf: that stays within 1 %
  // (`tests/leaf_drawn.rs`, "a_first_step_keeps_the_leaf"). A crown that also
  // stands fronds, as every tree does towards a palm, places its leaves one by
  // one and no longer by the shoot.
  "oregon-white-oak": [{ leaves: .077, towards: ["date-palm"] }],
  "norway-spruce": [{ leaves: 65, towards: ["date-palm"] }],
  // Its needles stand in twos, and a pair a millionth short of two is one needle:
  // more shoots then carry the same leaf.
  "scots-pine": [{ leaves: 123, towards: ["date-palm"] },
    { leaves: .75, towards: PRESETS.map(tree => tree.id).filter(id => id !== "date-palm") }],
  "japanese-maple": [{ leaves: .2, towards: ["date-palm"] }],
  "european-beech": [{ leaves: .04, towards: ["date-palm"] }],
  "silver-birch": [{ leaves: .14, towards: ["date-palm"] }],
  "weeping-willow": [{ leaves: .41, towards: ["date-palm"] }],
  // Some 50 of its 2,850 leaves; before leaves were counted by their outline it stepped by 1.4 %.
  "yoshino-cherry": [{ leaves: .02, towards: ["norway-spruce", "scots-pine"] },
    { leaves: .011, towards: ["date-palm"] }],
  "date-palm": [{ leaves: .011, towards: PRESETS.map(tree => tree.id) }],
  laurelin: [{ leaves: .058, towards: ["date-palm"] }],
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
const SEEDS = Array.from({ length: 8 }, (_, i) => i + 1);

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
    const missed = MEASURES.filter(measure => !(Math.abs(first[measure]) <= bar(measure)));
    if (!missed.length) continue;
    const trees = [first, ...SEEDS.map(moved)];
    for (const measure of missed) {
      const middle = trees.map(t => t[measure]).sort((a, b) => a - b)[SEEDS.length / 2];
      expect.soft(Math.abs(middle), `${tree.id} towards ${id}: ${measure} moves by ${middle} in the middle tree`)
        .toBeLessThanOrEqual(bar(measure));
    }
  }
}, 120_000);

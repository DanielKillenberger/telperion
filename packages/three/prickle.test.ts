import { afterAll, beforeAll, expect, it } from "vitest";
import { type InstancedMesh, Matrix4, type Mesh, PerspectiveCamera } from "three";
import { LEAF_WORDS, TreeEngine, presetById, type Family, type TreeOutput } from "telperion";
import { ThreeForest } from "./forest";
import { buildThreeTree } from "./three";

/* Prickles on the bark: a mesh of their own, never drawn as a flower. */
const smooth = structuredClone(presetById("yoshino-cherry")!) as Family;
smooth.age = 10;
const family = structuredClone(smooth);
Object.assign(family.traits.form, { prickleDensity: 200, prickleLife: 40 });
let engine: TreeEngine, bare: TreeOutput, output: TreeOutput;
beforeAll(async () => {
  engine = await TreeEngine.create();
  bare = engine.build(smooth, { surface: true, foliage: true, steps: true });
  output = engine.build(family, { surface: true, foliage: true, steps: true, motion: true });
});
afterAll(() => engine.dispose());
const named = (of: { children: unknown[] }, name: string) => (of.children as Mesh[]).filter(m => m.name === name) as InstancedMesh[];

it("draws them beside the flowers, which stay as they were", () => {
  expect(bare.prickles).toBeUndefined();
  expect(output.organ!.leaves).toEqual(bare.organ!.leaves);
  expect(output.organ!.positions).toEqual(bare.organ!.positions);
  const { prickles } = output, count = prickles!.leaves.length / LEAF_WORDS, tree = buildThreeTree(output, family);
  expect(count).toBeGreaterThan(50);
  expect(prickles!.limbIds!.length).toBe(count);
  const [mesh, ...others] = named(tree, "prickles");
  expect([mesh.count, others.length]).toEqual([count, 0]);
  expect(named(tree, "flowers")[0].count).toBe(bare.organ!.leaves.length / LEAF_WORDS);
  tree.dispose();
});

it("narrows each across its limb and nowhere else, the more the thinner that is", () => {
  const tree = buildThreeTree(output, family), at = named(tree, "prickles")[0].instanceMatrix.array, { widths } = output.prickles!;
  const long = (from: number) => Math.hypot(at[from], at[from + 1], at[from + 2]);
  widths!.forEach((wide, i) => {
    expect(long(16 * i) / long(16 * i + 4)).toBeCloseTo(wide, 5);
    expect(long(16 * i + 8) / long(16 * i + 4)).toBeCloseTo(1, 5);
  });
  expect(Math.min(...widths!)).toBeGreaterThan(0.2);
  expect(Math.max(...widths!)).toBeGreaterThan(0.8);
  expect(Math.max(...widths!)).toBeLessThan(1);
  tree.dispose();
});

it("runs from the bark's colour at the foot to cork at the point", () => {
  const tree = buildThreeTree(output, family), { up } = output.prickles!, { barkRed, barkGreen, barkBlue } = family.material;
  const colours = named(tree, "prickles")[0].geometry.getAttribute("color").array;
  const of = (v: number) => Array.from(colours.subarray(3 * v, 3 * v + 3));
  expect([Math.min(...up), Math.max(...up)]).toEqual([0, 1]);
  of(up.indexOf(0)).forEach((c, k) => expect(c).toBeCloseTo([barkRed, barkGreen, barkBlue][k], 6));
  of(up.indexOf(1)).forEach((c, k) => expect(c).toBeCloseTo([0.29, 0.255, 0.22][k], 6));
  tree.dispose();
});

it("draws all of them on a forest's near tree and none on a far one", () => {
  const forest = new ThreeForest([{ family, output }], { maps: false });
  const drawn = (z: number, height: number, view: PerspectiveCamera) => {
    const tree = forest.plant(0, new Matrix4().setPosition(0, -1.7, z));
    forest.update(view, height);
    const { length } = output.prickles!.up;
    const count = (forest.children as InstancedMesh[]).filter(m => m.visible && m.geometry.getAttribute("position").count === length).reduce((n, m) => n + m.count, 0);
    forest.fell(tree);
    return count;
  };
  expect(drawn(-7, 28800, new PerspectiveCamera(170, 1, 0.01, 5000))).toBe(output.prickles!.leaves.length / LEAF_WORDS);
  expect(drawn(-300, 1440, new PerspectiveCamera(50, 1, 0.1, 5000))).toBe(0);
  forest.dispose();
});

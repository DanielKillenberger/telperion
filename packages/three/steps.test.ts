import { readFileSync } from "node:fs";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { Box3, type BufferGeometry, type Material } from "three";
import { ORDINARY, TreeEngine, presetById, type Family, type TreeOutput } from "telperion";
import { vary } from "./colour";
import { KIND } from "./light";
import { buildThreeSteps } from "./three";

/* The steps of a grown tree as the public engine gives them and as Three.js
 * takes them. What they look like is tests/browser/three-steps.mjs's. */
let engine: TreeEngine;
beforeAll(async () => { engine = await TreeEngine.create(); });
afterAll(() => engine.dispose());

function grown(id: string, age: number, steps: boolean | { finest: number } = true): { family: Family; output: TreeOutput } {
  const family = structuredClone(presetById(id)!);
  family.age = age;
  return { family, output: engine.build(family, { surface: true, foliage: true, steps }) };
}
const triangles = (geometry: BufferGeometry) => geometry.index!.count / 3;

describe("the steps of a tree", () => {
  it.each([["norway-spruce", 12], ["silver-birch", 10], ["yoshino-cherry", 10]] as const)("%s stands whole at every step", (id, age) => {
    const { family, output } = grown(id, age);
    const made = buildThreeSteps(output, family);
    const { max } = output.diagnostics.surfaceBounds!;
    expect(made.steps.length).toBeGreaterThan(1);
    made.steps.forEach((step, k) => {
      const box = new Box3();
      for (const part of [step.foliage, step.wood]) {
        const count = part.getAttribute("position").count;
        for (const name of ["normal", "color"]) expect(part.getAttribute(name).count).toBe(count);
        expect(Math.max(...part.index!.array.slice(0, 3000))).toBeLessThan(count);
        part.computeBoundingBox();
        box.union(part.boundingBox!);
      }
      // The leader stays: no step is lower than the tree by a group.
      expect(Math.abs(box.max.y - max[1])).toBeLessThan(step.error);
      if (!k) return;
      expect(step.error).toBeCloseTo(made.steps[k - 1].error * Math.SQRT1_2, 12);
      expect(triangles(step.foliage)).toBeGreaterThan(triangles(made.steps[k - 1].foliage));
    });
    made.dispose();
  });

  it("carries no leaves in midwinter", () => {
    const { family, output } = grown("oregon-white-oak", 6), leaves = ({ steps }: TreeOutput) => steps!.levels.map(step => step.foliage.indices.length);
    expect(Math.min(...leaves(output))).toBeGreaterThan(0);
    family.bloom.displayPhase = 0;
    expect(Math.max(...leaves(engine.build(family, { surface: true, foliage: true, steps: true })))).toBe(0);
  });

  it("cuts a lobed leaf to its outline and leaves whole one whose mesh follows it", () => {
    const oak = grown("oregon-white-oak", 6), birch = grown("silver-birch", 6);
    const [cut, whole] = [oak, birch].map(({ output, family }) => buildThreeSteps(output, family));
    expect(birch.output.foliage?.mask).not.toBeNull();
    expect(cut.foliage.map).not.toBeNull();
    expect(cut.foliage.alphaTest).toBe(0.5);
    expect(cut.steps[0].foliage.hasAttribute("uv")).toBe(true);
    expect(whole.foliage.map).toBeNull();
    expect(whole.steps[0].foliage.hasAttribute("uv")).toBe(false);
  });

  it("writes a leaf vertex's shade and its place on the leaf as whole shares", () => {
    const { output, family } = grown("oregon-white-oak", 6), made = buildThreeSteps(output, family), { placements, skyVisibility, coords, flowers } = output.steps!.levels[0].foliage;
    const [shade, uv] = ["aShade", "uv"].map(name => made.steps[0].foliage.getAttribute(name).array), last = placements.length - 1;
    for (const v of [0, last >> 1, last]) {
      const [hue, brightness] = vary(placements[v]).map(share => Math.round(255 * share)), leaf = v < flowers;
      expect([...shade.slice(4 * v, 4 * v + 4)]).toEqual([255 - skyVisibility[v], leaf ? KIND.leaf : KIND.flower, hue, brightness]);
      expect([...uv.slice(2 * v, 2 * v + 2)]).toEqual((leaf ? [coords[2 * v], 0.5 + 0.5 * coords[2 * v + 1]] : [0.5, 0.5]).map(share => Math.round(65535 * share)));
    }
    made.dispose();
  });

  it("draws a step's leaves with their own surface, and as many of their sides as the leaf shows", () => {
    const { output, family } = grown("norway-spruce", 6), { leaf, levels } = output.steps!, made = buildThreeSteps(output, family);
    expect(leaf!.mean.map(side => side.length)).toEqual([4, 4]);
    const shown = made.steps.at(-1)!.foliage.getAttribute("aAlong"), count = levels.at(-1)!.foliage.placements.length;
    const share = (side: number) => Array.from({ length: count }, (_, v) => shown.getZ(v)).filter(z => Math.abs(z - side) < 0.01).length / count;
    expect(share(0.25)).toBeCloseTo(leaf!.sides[0], 1);
    expect(share(0.5)).toBeCloseTo(leaf!.sides[1], 1);
    // Without the light in the crown nothing reads them.
    expect(buildThreeSteps(output, family, { maps: false }).foliage.customProgramCacheKey()).not.toBe(made.foliage.customProgramCacheKey());
    made.dispose();
  });

  it("spares a broad leaf the number that tells a needle's sides apart", () => {
    const { output, family } = grown("oregon-white-oak", 6), made = buildThreeSteps(output, family), [upper, under] = output.steps!.leaf!.sides;
    expect(upper + under).toBeLessThan(0.01);
    expect(made.steps.map(s => s.foliage.hasAttribute("aAlong"))).toEqual(made.steps.map(() => false));
    made.dispose();
  });

  it("knows a leaf's surface and its margin where no whole leaves are asked for", () => {
    const family = structuredClone(presetById("oregon-white-oak")!);
    family.age = 4;
    family.material!.marginWidth = 0.2;
    const [alone, beside] = [false, true].map(foliage => engine.build(family, { foliage, steps: true }));
    expect(alone.maps.margin).toBeGreaterThan(0);
    expect(alone.maps.margin).toBe(beside.maps.margin);
    expect(alone.steps!.leaf).toEqual(beside.steps!.leaf);
  });

  it("comes with the twigs of a shrub whose opposite shoots leave their joints as one", () => {
    const over = (base: Record<string, unknown>, own: Record<string, unknown>): Record<string, unknown> => ({ ...base, ...Object.fromEntries(Object.entries(own).map(([key, value]) =>
      [key, value && typeof value === "object" ? over(base[key] as Record<string, unknown>, value as Record<string, unknown>) : value])) });
    const recipe = JSON.parse(readFileSync(new URL("../../crates/telperion-core/tests/rosemary.json", import.meta.url), "utf8"));
    const { twigs } = engine.build({ ...over({ ...ORDINARY }, recipe), skeleton: { ...ORDINARY.skeleton, seed: 1 } } as unknown as Family, { surface: true, foliage: true, steps: true }).steps!;
    expect(twigs!.wood.indices.length).toBeGreaterThan(0);
  });

  it("gives only the coarser steps to a game that never comes close", () => {
    const all = grown("norway-spruce", 12).output.steps!.levels, few = grown("norway-spruce", 12, { finest: 0.4 }).output.steps!.levels;
    expect(few.map(s => s.error)).toEqual(all.map(s => s.error).filter(e => e >= 0.4));
    expect(few[0].foliage.positions).toEqual(all[0].foliage.positions);
    expect(() => grown("norway-spruce", 6, { finest: -1 })).toThrow(/steps/);
  });

  it("asks for a build that has them, and frees all it made", () => {
    const family = structuredClone(presetById("norway-spruce")!);
    family.age = 6;
    const plain = engine.build(family, { surface: true, foliage: true });
    expect(plain.steps).toBeUndefined();
    expect(() => buildThreeSteps(plain, family)).toThrow(/steps: true/);
    const { output } = grown("oregon-white-oak", 6), made = buildThreeSteps(output, structuredClone(presetById("oregon-white-oak")!));
    let freed = 0;
    const owned: { addEventListener(type: "dispose", fn: () => void): void }[] = [made.foliage as Material, made.wood, made.foliage.map!, ...made.steps.flatMap(s => [s.foliage, s.wood])];
    owned.forEach(o => o.addEventListener("dispose", () => freed++));
    made.dispose();
    expect(freed).toBe(owned.length);
  });
});

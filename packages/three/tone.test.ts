import { afterAll, beforeAll, expect, it } from "vitest";
import type { InstancedMesh } from "three";
import { LEAF_WORDS, presetById, TreeEngine, type TreeOutput } from "telperion";
import { buildThreeTree } from "./three";

let engine: TreeEngine;
beforeAll(async () => { engine = await TreeEngine.create(); });
afterAll(() => engine.dispose());

/** `all`, `size` numbers to a leaf, with the first leaf last. */
function reversed<T extends Uint8Array | Uint32Array>(all: T, size: number): T {
  const out = all.slice() as T, count = all.length / size;
  for (let i = 0; i < count; i++) out.set(all.subarray(i * size, (i + 1) * size), (count - 1 - i) * size);
  return out;
}

it("keeps a leaf's tone where the leaf has another place in the list", () => {
  const family = { ...structuredClone(presetById("silver-birch")!), age: 4 };
  const output = engine.build(family, { surface: true, foliage: true }), foliage = output.foliage!;
  const turned: TreeOutput = { ...output, foliage: { ...foliage, leaves: reversed(foliage.leaves, LEAF_WORDS), skyVisibility: reversed(foliage.skyVisibility, 1) } };
  const [as, back] = [output, turned].map(from => {
    const mesh = buildThreeTree(from, family).children.find(m => m.name === "foliage") as InstancedMesh;
    return { count: mesh.count, colours: mesh.instanceColor!.array, shade: mesh.geometry.getAttribute("aShade").array };
  });
  expect(as.count).toBeGreaterThan(1000);
  let changed = 0;
  for (let i = 0; i < as.count; i++) {
    const j = as.count - 1 - i;
    if ([0, 1, 2].some(k => as.colours[3 * i + k] !== back.colours[3 * j + k]) || [0, 1, 2, 3].some(k => as.shade[4 * i + k] !== back.shade[4 * j + k])) changed++;
  }
  expect(changed).toBe(0);
  // And the leaves are not all of one tone.
  expect(new Set(as.shade.filter((_, k) => k % 4 === 2)).size).toBeGreaterThan(200);
});

import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { PRESETS, TreeEngine } from "../src/browser/core";
import { portrait, SIZE } from "./portrait-raster";

const hash = (image: Uint8ClampedArray) => createHash("sha256").update(image).digest("hex");

it("projects each shipped sample with a distinct silhouette and transparent margins", async () => {
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  const silhouettes = new Set<string>();
  for (const family of PRESETS) {
    const output = engine.build(family, { structure: true, foliage: true });
    const pixels = portrait(family, output);
    expect(pixels).toHaveLength(SIZE * SIZE * 4);
    const alpha = pixels.filter((_, i) => i % 4 === 3);
    const visible = alpha.filter(Boolean).length;
    expect(visible, family.name).toBeGreaterThan(SIZE);
    expect(visible).toBeLessThan(SIZE * SIZE);
    expect(alpha.slice(0, SIZE).some(Boolean)).toBe(false);
    silhouettes.add(hash(alpha));
    if (output.organ) {
      const bare = hash(portrait(family, { ...output, organ: undefined }));
      expect(bare).not.toBe(hash(pixels));
      // A batch of stalks without florets contributes no flower marks.
      const leaves = output.organ.leaves.slice();
      for (let i = 2; i < leaves.length; i += 3) leaves[i] |= 0x80000000;
      expect(hash(portrait(family, { ...output, organ: { ...output.organ, leaves } }))).toBe(bare);
    }
  }
  expect(silhouettes.size).toBe(PRESETS.length);
  engine.dispose();
});

it("follows the actual sample seed, age, wood and leaf material", async () => {
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  const tree = structuredClone(PRESETS[0]);
  const build = () => engine.build(tree, { structure: true, foliage: true });
  const output = build();
  const original = hash(portrait(tree, output));
  expect(hash(portrait(tree, build()))).toBe(original);
  const material = structuredClone(tree.material);
  tree.material.barkBlue = 1;
  expect(hash(portrait(tree, output))).not.toBe(original);
  tree.material = { ...material, leafFrontBlue: 1 };
  expect(hash(portrait(tree, output))).not.toBe(original);
  tree.material = material;
  tree.skeleton.seed++;
  expect(hash(portrait(tree, build()))).not.toBe(original);
  tree.skeleton.seed--;
  tree.age = 10;
  expect(hash(portrait(tree, build()))).not.toBe(original);
  engine.dispose();
});

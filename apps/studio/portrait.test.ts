import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { PRESETS, TreeEngine } from "telperion";
import { portrait, SIZE } from "./portrait-raster";

type Image = Uint8ClampedArray;
const covered = (image: Image) => image.filter((alpha, i) => i % 4 === 3 && alpha > 0).length;
/** How many columns the picture fills, and the mean colour of a row's wood. */
const breadth = (image: Image) => new Set(Array.from({ length: SIZE * SIZE }, (_, i) => i)
  .filter(i => image[4 * i + 3]).map(i => i % SIZE)).size;
const row = (image: Image, y: number) => {
  const marked = Array.from({ length: SIZE }, (_, x) => 4 * (y * SIZE + x)).filter(at => image[at + 3]);
  return [0, 1, 2].map(k => marked.reduce((sum, at) => sum + image[at + k], 0) / marked.length);
};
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

it("draws a broad leaf as wide as its prototype", async () => {
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  const beech = structuredClone(PRESETS.find(p => p.name === "European beech")!);
  beech.age = 1; // few leaves, none behind another
  const tree = engine.build(beech, { structure: true, foliage: true });
  const drawn = (foliage: Partial<NonNullable<typeof tree.foliage>>) =>
    covered(portrait(beech, { ...tree, foliage: { ...tree.foliage!, ...foliage } }));
  const wood = drawn({ leaves: new Uint32Array() });
  const blades = (width: number) => {
    const positions = tree.foliage!.positions.map((at, i) => i % 3 ? at : at * width);
    return drawn({ positions }) - wood;
  };
  expect(blades(1)).toBeGreaterThan(1.3 * blades(0.05));
  // Even below the outline threshold, a narrower blade should cover less.
  expect(blades(0.05)).toBeGreaterThan(blades(0.01));
  engine.dispose();
});

it("keeps shaded autumn leaves more golden than exposed leaves at the same height", async () => {
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  const beech = structuredClone(PRESETS.find(p => p.name === "European beech")!);
  beech.age = 1;
  Object.assign(beech.bloom, { displayPhase: 0.75, senescence: 0.63, senescenceDuration: 0.2, anthocyanin: 0 });
  const tree = engine.build(beech, { structure: true, foliage: true });
  const warmth = (sky: number) => {
    const foliage = { ...tree.foliage!, skyVisibility: tree.foliage!.skyVisibility.map(() => sky) };
    const [red, green] = row(portrait(beech, { ...tree, foliage }), SIZE / 3);
    return red / green;
  };
  expect(warmth(0)).toBeLessThan(warmth(255));
  engine.dispose();
});

it("keeps a subpixel twig connected without letting its extra width hide leaves", async () => {
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  const beech = structuredClone(PRESETS.find(p => p.name === "European beech")!);
  beech.age = 5;
  const tree = engine.build(beech, { structure: true, foliage: true });
  tree.foliage!.bounds = { min: [-1, 0, -1], max: [1, 2, 1] };
  // One vertical twig, a quarter pixel off the centre column, crossing the crown.
  const pixel = 2 / (SIZE - 10), x = pixel / 4;
  const draw = (z: number, radius: number) => {
    const values = new Float64Array([x, 0, z, radius, radius, 0, x, 2, z, radius, radius, 0]);
    const topology = new Uint32Array([0xffffffff, 0, 0, 0, 0, 0]);
    return portrait(beech, { ...tree, structure: { ...tree.structure!, values, topology } });
  };
  const thin = draw(2, pixel / 8);
  for (let y = 5; y <= SIZE - 5; y++) expect(thin[4 * (y * SIZE + SIZE / 2) + 3]).toBe(255);
  expect(hash(thin)).toBe(hash(draw(-2, pixel / 8)));
  expect(hash(draw(2, pixel))).not.toBe(hash(draw(-2, pixel)));
  engine.dispose();
});

it("shows a flat crown from its broad side", async () => {
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  const palm = structuredClone(PRESETS.find(p => p.name === "Date palm")!);
  Object.assign(palm.canopy, { rosetteDivergence: 180, rosettePitch: 0, rosettePitchSpread: 73 });
  const fan = engine.build(palm, { structure: true, foliage: true });
  const { min, max } = fan.foliage!.bounds!;
  const [narrow, wide] = [max[0] - min[0], max[2] - min[2]].sort((a, b) => a - b);
  const height = max[1] - Math.min(0, min[1]);
  // The fan fills the breadth its broad side has at the card's scale.
  expect(narrow / wide).toBeLessThan(0.75);
  expect(breadth(portrait(palm, fan))).toBeGreaterThan(0.85 * (SIZE - 10) * Math.min(1, wide / height));
  engine.dispose();
});

it("gives low, thick wood the old bark and the wood above it the young", async () => {
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  const palm = structuredClone(PRESETS.find(p => p.name === "Date palm")!);
  Object.assign(palm.material, {
    barkRed: 0.02, barkGreen: 0.3, barkBlue: 0.02, matureRed: 0.4, matureGreen: 0.4, matureBlue: 0.4,
    shootRadius: 0, matureRadius: 0.01, matureSpan: 0, upperBarkHeight: 2, upperBarkSpan: 0,
  });
  const image = portrait(palm, engine.build(palm, { structure: true, foliage: true }));
  const [red, green] = row(image, SIZE - 8);
  expect(red / green).toBeGreaterThan(0.9);
  const [upperRed, upperGreen] = row(image, Math.floor(SIZE * 0.6));
  expect(upperRed / upperGreen).toBeLessThan(0.5);
  engine.dispose();
});

it("turns a deciduous crown on its autumn date and leaves an evergreen green", async () => {
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  const warmth = (name: string, phase: number) => {
    const tree = structuredClone(PRESETS.find(p => p.name === name)!);
    Object.assign(tree.bloom, { displayPhase: phase, senescence: 0.7, senescenceDuration: 0.2, anthocyanin: 1 });
    const [red, green] = row(portrait(tree, engine.build(tree, { structure: true, foliage: true })), Math.floor(SIZE / 3));
    return red / green;
  };
  expect(warmth("European beech", 0.5)).toBeLessThan(1);
  expect(warmth("European beech", 0.82)).toBeGreaterThan(1.3);
  expect(warmth("Norway spruce", 0.82)).toBeCloseTo(warmth("Norway spruce", 0.5));
  engine.dispose();
});

it("keeps the leaves that live into a second year as green as in summer", async () => {
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  const tree = structuredClone(PRESETS.find(p => p.name === "European beech")!);
  tree.traits.wood.leafYears = 1.75;
  tree.bloom.displayPhase = 0.95;
  // The fall is over by then, so every leaf the core still places is one of these.
  const output = engine.build(tree, { structure: true, foliage: true });
  const summer = { ...tree, bloom: { ...tree.bloom, displayPhase: 0.5 } };
  expect(output.foliage!.leaves.length).toBeGreaterThan(0);
  expect(hash(portrait(tree, output))).toBe(hash(portrait(summer, output)));
  engine.dispose();
});

it("shows the roots a limb lets down", async () => {
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  const tree = structuredClone(PRESETS.find(p => p.name === "European beech")!);
  tree.age = 30;
  Object.assign(tree.traits.roots, { adventitiousRooting: 1, aerialPersistence: 1, rootGravitropism: 1 });
  const output = engine.build(tree, { structure: true, foliage: true });
  const { stations, ends } = output.structure!.roots;
  expect(stations.length / 5).toBe(ends.at(-1));
  const none = { stations: new Float64Array(), ends: new Uint32Array() };
  // The lowest eighth of the card, under the crown.
  const under = (image: Image) => covered(image.subarray(4 * SIZE * Math.floor(SIZE * 7 / 8)));
  const rootless = portrait(tree, { ...output, structure: { ...output.structure!, roots: none } });
  expect(under(portrait(tree, output))).toBeGreaterThan(1.3 * under(rootless));
  engine.dispose();
});

it("cuts the trunk flat at the ground", async () => {
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  const palm = structuredClone(PRESETS.find(p => p.name === "Date palm")!);
  const { structure, ...output } = engine.build(palm, { structure: true, foliage: true });
  // Some nine pixels thick, the trunk's foot is wide enough to read its corners.
  const radius = 4.5 * output.foliage!.bounds!.max[1] / (SIZE - 10);
  const values = structure!.values.map((at, i) => i % 6 > 2 ? radius : at);
  const none = { stations: new Float64Array(), ends: new Uint32Array() };
  const image = portrait(palm, { ...output, structure: { ...structure!, values, roots: none } });
  const widths = Array.from({ length: SIZE }, (_, y) =>
    covered(image.subarray(4 * SIZE * y, 4 * SIZE * (y + 1)))).filter(Boolean);
  expect(widths.at(-1)).toBeGreaterThan(0.9 * widths.at(-8)!);
  engine.dispose();
});

const coned = (rows: object) => {
  const family = structuredClone(PRESETS.find(p => p.id === "scots-pine")!);
  family.age = 12;
  Object.assign(family.bloom, {
    flowering: 1, florets: 1, rachis: 0, pedicel: 0.006, lasts: 0.05, stagger: 0, fruitSet: 1, ovaryExpansion: 1, ovaryElongation: 20, petals: 1, stamens: 64, petalody: 1,
    axisGrowth: 1, persistence: 1, fruitRipening: 0.6, fruitHang: 0.4, stamenLength: 0.02, stamenWidth: 0.017, open: 30, displayPhase: (family.bloom.opens + 0.5) % 1, ...rows,
  });
  return family;
};

it("draws a shut cone round next to no core", async () => {
  const engine = await TreeEngine.create(), family = coned({ ovaryExpansion: 1e-20 });
  expect(portrait(family, engine.build(family, { structure: true, foliage: true })).some(Boolean)).toBe(true);
  engine.dispose();
});

it("draws a fruit whose scales have fallen", async () => {
  const engine = await TreeEngine.create(), family = coned({ persistence: 0, displayPhase: 0.15 });
  const output = engine.build(family, { structure: true, foliage: true }), { development, scales } = output.organ!;
  expect([scales![0], development![0] >>> 8 & 255]).toEqual([0, 255]);
  const none = { ...output, organ: { ...output.organ!, development: development!.map(() => 0) } };
  expect(hash(portrait(family, output))).not.toBe(hash(portrait(family, none)));
  // A tiny fruit should yield more of the picture to the foliage behind it.
  const bare = portrait(family, { ...output, organ: undefined });
  const changed = (size: number) => {
    const positions = output.organ!.positions.map((at, i) => i % 3 ? at : at * size);
    const organ = { ...output.organ!, scales: undefined, positions };
    return portrait(family, { ...output, organ }).filter((v, i) => v !== bare[i]).length;
  };
  expect(changed(0.25)).toBeGreaterThan(changed(0.1));
  engine.dispose();
});

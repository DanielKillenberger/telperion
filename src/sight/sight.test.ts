import { beforeAll, describe, expect, it } from "vitest";
import * as leaf from "../browser/leaf";
import { TreeEngine, type TreeOutput } from "../browser/core";
import { presetById } from "../browser/presets";
import { cards, score, stand, truth } from "../../scripts/sight-truth.mjs";
import { createSight, leafPieces, measureLeaf, PlacedSight, SightForest, visibleThrough, type Point, type Seen, type Sight } from "./index";
import * as entry from "./index";

const grow = (id: string, phase?: number): TreeOutput => {
  const family = structuredClone(presetById(id));
  if (phase !== undefined) family.bloom.displayPhase = phase;
  return engine.build(family, { surface: true, foliage: true, structure: true });
};
const at = (x: number, y: number, z: number): Point => ({ x, y, z });
/** Even random numbers in 0 to 1 that repeat. */
const random = (state: number) => () => (state = (state * 1664525 + 1013904223) >>> 0) / 2 ** 32;

let engine: TreeEngine, birch: TreeOutput, sight: Sight;
beforeAll(async () => { engine = await TreeEngine.create(); birch = grow("silver-birch"); sight = createSight(birch); });

/* A short run of scripts/sight-truth.mjs, whose full run holds the spec's
 * bars; these leave room for a quarter of its lines and of its rays. */
describe("the answer against true rays", () => {
  const holds = (tree: Parameters<typeof truth>[0], agree: number, error: number, s = createSight(tree as TreeOutput)) => {
    const got = score(truth(tree, leaf, { lines: 150, rays: 48 }), (eye, target, radius) => s.visible(eye, target, radius));
    expect(got.agree).toBeGreaterThanOrEqual(agree);
    expect(got.error).toBeLessThanOrEqual(error);
  };
  it("holds for a birch in leaf", () => holds(birch, 0.93, 0.06));
  it("holds for a bare birch, which hides with its wood alone", () => {
    const bare = grow("silver-birch", 0.97), s = createSight(bare), eye = at(-12, 1.7, 3), crown = at(8, 9, -2);
    expect(bare.foliage!.leaves.length).toBe(0);
    expect(s.visible(eye, crown, 0.4)).toBeGreaterThan(2 * sight.visible(eye, crown, 0.4));
    holds(bare, 0.9, 0.06);
  });
  it("holds for a cherry in bloom, which hides with its flowers", () => {
    const cherry = grow("yoshino-cherry"), eye = at(-8, 1.7, 0), crown = at(5, 5, 0);
    expect(createSight(cherry).visible(eye, crown, 0.4)).toBeLessThan(createSight({ ...cherry, organ: undefined }).visible(eye, crown, 0.4));
    holds(cherry, 0.9, 0.07);
  });
  it("holds for our wood under a game's own leaf cards, with none of our leaves built", () => {
    const tree = engine.build(presetById("oregon-white-oak"), { surface: true, structure: true });
    expect(tree.foliage).toBeUndefined();
    for (const [size, crossed] of [[0.5, true], [1, true], [0.3, false]] as const) {
      const own = cards(tree, entry, { size, area: 60, crossed }), sight = createSight(tree, { leaves: leafPieces(own.mesh, own.matrices) });
      holds([{ tree, cards: own }], 0.92, 0.055, sight);
    }
  });
});

describe("a leaf's mean silhouette", () => {
  const still = Float32Array.of(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1);
  const square = { positions: Float32Array.of(0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0), indices: Uint32Array.of(0, 1, 2, 0, 2, 3) };
  it("is half a flat leaf's area, and a quarter of a cube's surface", () => {
    expect(measureLeaf(square).area).toBeCloseTo(0.5, 1);
    const positions = Float32Array.from({ length: 24 }, (_, i) => (Math.floor(i / 3) >> i % 3) & 1);
    const indices = Uint32Array.of(0, 1, 3, 0, 3, 2, 4, 5, 7, 4, 7, 6, 0, 1, 5, 0, 5, 4, 2, 3, 7, 2, 7, 6, 0, 2, 6, 0, 6, 4, 1, 3, 7, 1, 7, 5);
    expect(measureLeaf({ positions, indices }).area).toBeCloseTo(1.5, 1);
  });
  it("leaves out what the outline cuts away", () => {
    const uv = Float32Array.of(0, 0, 1, 0, 1, 1, 0, 1), data = Uint8Array.from({ length: 16 }, (_, i) => [0, 200, 0, i < 8 ? 100 : 0][i % 4]);
    const area = (alpha: object) => measureLeaf({ ...square, uv, alpha: { width: 2, height: 2, data, ...alpha } }).area;
    expect(area({})).toBe(0);
    expect(area({ cutoff: 0.3 })).toBeCloseTo(0.25, 1);
    expect(area({ channel: 1 })).toBeCloseTo(0.5, 1);
  });
  it("reads an image from its top row where the texture is flipped", () => {
    // Only the lower half of the texture is drawn, and only its first row is filled.
    const data = Uint8Array.from({ length: 16 }, (_, i) => i < 8 ? 255 : 0), uv = Float32Array.of(0, 0, 1, 0, 1, 0.4, 0, 0.4);
    const area = (flipY: boolean) => measureLeaf({ ...square, uv, alpha: { width: 2, height: 2, data, flipY } }).area;
    expect(area(false)).toBeCloseTo(0.5, 1);
    expect(area(true)).toBe(0);
  });
  it("follows each placement's matrix, stretched ones too", () => {
    const m = [...still, ...still.map((v, i) => i === 0 ? 3 : i === 5 ? 2 : i === 10 ? 7 : i === 12 ? 9 : v)];
    const { positions, areas, radii } = leafPieces(square, m), { area, radius } = measureLeaf(square);
    expect([...positions]).toEqual([0.5, 0.5, 0, 10.5, 1, 0]);
    expect(areas[0]).toBeCloseTo(area, 5);
    expect(areas[1]).toBeCloseTo(6 * area, 5); // a square in x and y grows by those two
    expect(radii[0]).toBeCloseTo(radius, 5);
  });
  it("refuses a malformed mesh or placement by name", () => {
    expect(() => measureLeaf({ positions: [0, 0, 0, 1, 0, Number.NaN, 1, 1, 0] })).toThrow("sight: a leaf's mesh");
    expect(() => measureLeaf({ ...square, indices: [0, 1, 4] })).toThrow("sight: a leaf's mesh");
    expect(() => measureLeaf({ ...square, alpha: { width: 1, height: 1, data: [0, 0, 0, 255] } })).toThrow("sight: a leaf with an alpha");
    expect(() => leafPieces(square, [1, 2, 3])).toThrow("sight: leaf matrices");
  });
});

describe("leaves of the game's own", () => {
  const one = (radius: number, area = 1) => createSight(birch, { leaves: { positions: [30, 5, 0], areas: [area], radii: [radius] } });
  it("hide where they are put, and nothing is hidden twice by our own", () => {
    const eye = at(30, 5, -9), target = at(30, 5, 9);
    expect(sight.visible(eye, target, 0.1)).toBe(1);
    expect(one(0.1).visible(eye, target, 0.1)).toBeLessThan(0.5);
    const wood = createSight(birch, { leaves: "none" }), through = [at(-12, 1.7, 3), at(8, 9, -2)] as const;
    expect(wood.visible(...through, 0.4)).toBeGreaterThan(2 * sight.visible(...through, 0.4));
    expect(createSight(birch, { leaves: [] }).visible(...through, 0.4)).toBe(wood.visible(...through, 0.4));
  });
  it("spread over the cells a large one covers", () => {
    const beside = [at(31.5, 5, -9), at(31.5, 5, 9)] as const, large = one(3, 9);
    expect(large.visible(...beside, 0.1)).toBeLessThan(0.98);
    expect(large.visible(...beside, 0.1)).toBeGreaterThan(large.visible(at(30, 5, -9), at(30, 5, 9), 0.1));
    expect(large.visible(at(33.5, 5, -9), at(33.5, 5, 9), 0.1)).toBe(1);
  });
  it("are refused by name where they are malformed", () => {
    expect(() => createSight(birch, { leaves: { positions: [0, 1], areas: [1], radii: [1] } })).toThrow("sight: leaves have");
    for (const leaves of [{ positions: [0, Number.NaN, 0], areas: [1], radii: [1] }, { positions: [0, 1, 0], areas: [-1], radii: [1] }, { positions: [0, 1, 0], areas: [1], radii: [Infinity] }])
      expect(() => createSight(birch, { leaves })).toThrow("sight: a leaf's position, area and radius");
  });
});

describe("a query", () => {
  it("is 1 past the tree and 0 through the trunk", () => {
    expect(sight.visible(at(30, 2, -20), at(30, 2, 20), 0.4)).toBe(1);
    expect(sight.visible(at(-3, 0.6, 0), at(3, 0.6, 0), 0.02)).toBe(0);
  });
  it("answers along an axis, at the eye itself and for a point", () => {
    for (const [eye, target] of [[at(0, 20, 0), at(0, 5, 0)], [at(-9, 6, 0), at(9, 6, 0)], [at(1, 6, 1), at(1, 6, 1)]]) for (const radius of [0, 0.4]) {
      const seen = sight.visible(eye, target, radius);
      expect(seen).toBeGreaterThanOrEqual(0);
      expect(seen).toBeLessThanOrEqual(1);
    }
  });
  it("answers for a target wider than it is far", () => {
    expect(sight.visible(at(40, 2, 0), at(40, 2, 0.1), 0.4)).toBe(1);
    expect(sight.visible(at(-0.5, 1, 0), at(0, 1, 0), 1)).toBeLessThan(0.9);
  });
  it("is the same from arrays a worker was sent", () => {
    const sent = createSight(structuredClone({ structure: birch.structure, foliage: birch.foliage }));
    expect(sent.visible(at(-9, 2, 1), at(6, 7, 0), 0.4)).toBe(sight.visible(at(-9, 2, 1), at(6, 7, 0), 0.4));
  });
  it("refuses bad input by name", () => {
    expect(() => createSight({ foliage: birch.foliage })).toThrow("sight: the tree has no structure");
    expect(() => createSight({ structure: birch.structure })).toThrow("sight: the tree has no foliage");
    const values = birch.structure!.values.slice();
    values[7] = Number.NaN;
    expect(() => createSight({ ...birch, structure: { ...birch.structure!, values } })).toThrow("sight: the tree's structure has a point that is not finite");
    expect(() => createSight(birch, { cells: 2 })).toThrow("sight: cells");
    const forest: Seen = new SightForest([new PlacedSight(sight)]);
    for (const asked of [sight, new PlacedSight(sight), forest]) {
      expect(() => asked.visible(at(0, Number.NaN, 0), at(1, 1, 1), 0.4)).toThrow("sight: eye and target");
      expect(() => asked.visible(at(0, 0, 0), at(1, Infinity, 1), 0.4)).toThrow("sight: eye and target");
      expect(() => asked.visible(at(0, 0, 0), at(2, Number.NaN, 0), 0.4)).toThrow("sight: eye and target");
      expect(() => asked.visible(at(0, 0, 0), at(1, 1, 1), -1)).toThrow("sight: radius");
    }
    expect(() => new PlacedSight(sight, at(0, 0, Number.NaN))).toThrow("sight: an instance's position");
    expect(() => new PlacedSight(sight, undefined, undefined, at(1, 2, 1))).toThrow("sight: an instance's scale");
    expect(() => new PlacedSight(sight, undefined, undefined, 0)).toThrow("sight: an instance's scale");
    expect(() => new PlacedSight(sight, undefined, { x: 0, y: 0, z: 0, w: 2 })).toThrow("sight: an instance's rotation");
  });
});

/** `p` of the tree in the world: turned by `q`, scaled, moved. */
function world(p: Point, q: { x: number; y: number; z: number; w: number }, size: number, to: Point): Point {
  const tx = 2 * (q.y * p.z - q.z * p.y), ty = 2 * (q.z * p.x - q.x * p.z), tz = 2 * (q.x * p.y - q.y * p.x);
  return at(
    to.x + size * (p.x + q.w * tx + q.y * tz - q.z * ty),
    to.y + size * (p.y + q.w * ty + q.z * tx - q.x * tz),
    to.z + size * (p.z + q.w * tz + q.x * ty - q.y * tx));
}

describe("placed trees", () => {
  const lean = { x: 0.1, y: 0.7, z: -0.3, w: Math.sqrt(1 - 0.01 - 0.49 - 0.09) }, to = at(40, 3, -70), size = 1.3;
  it("answer in the world as the tree does in its own space", () => {
    const placed = new PlacedSight(sight).set(to, lean, at(size, size, size)), rnd = random(3);
    let between = 0;
    for (let i = 0; i < 100; i++) {
      const eye = at(-10, 1 + 4 * rnd(), 8 * rnd() - 4), target = at(8, 1 + 12 * rnd(), 8 * rnd() - 4), own = sight.visible(eye, target, 0.4);
      expect(placed.visible(world(eye, lean, size, to), world(target, lean, size, to), 0.4 * size)).toBeCloseTo(own, 6);
      if (own > 0.01 && own < 0.99) between++;
    }
    expect(between).toBeGreaterThan(20);
  });
  it("multiply along a line", () => {
    const a = new PlacedSight(sight), b = new PlacedSight(sight, at(14, 0, 1)), eye = at(-9, 8, 4.5), target = at(24, 8, 4.5);
    const both = a.visible(eye, target, 0.4) * b.visible(eye, target, 0.4);
    expect(both).toBeGreaterThan(0);
    expect(both).toBeLessThan(1);
    expect(visibleThrough([a, b], eye, target, 0.4)).toBeCloseTo(both, 12);
    expect(new SightForest([a, b]).visible(eye, target, 0.4)).toBeCloseTo(both, 12);
    expect(new SightForest([]).visible(eye, target, 0.4)).toBe(1);
  });
});

describe("a forest", () => {
  it("finds exactly the trees a flat list finds, whatever their sizes", () => {
    for (const [count, seed] of [[1, 1], [40, 2], [700, 3]]) {
      const { trees, lines } = stand(entry, [sight], count, seed);
      // One tree that leans and one far larger than the rest.
      trees.push(new PlacedSight(sight, at(20, 0, 9), { x: 0.5, y: 0.1, z: 0, w: Math.sqrt(0.74) }), new PlacedSight(sight, at(-30, 2, 31), undefined, 6));
      const all = new SightForest(trees), bounds = trees.map(tree => tree.bounds());
      for (const { eye, target } of [...lines(100).slice(0, 60), ...lines(12).slice(0, 60), { eye: at(5, 40, 5), target: at(5, 1, 5) }]) {
        const met = new Set<PlacedSight>();
        let visits = 0;
        all.each(eye, target, 0.4, tree => { met.add(tree); visits++; });
        expect(visits).toBe(met.size);
        // The flat list: each tree's cylinder against points 5 cm apart.
        const steps = Math.ceil(20 * Math.hypot(target.x - eye.x, target.y - eye.y, target.z - eye.z));
        bounds.forEach(([x, z, foot, top, reach], i) => {
          let gap = Infinity;
          for (let k = 0; k <= steps; k++) {
            const u = k / steps, y = eye.y + u * (target.y - eye.y);
            gap = Math.min(gap, Math.max(Math.hypot(eye.x + u * (target.x - eye.x) - x, eye.z + u * (target.z - eye.z) - z) - reach, y - top, foot - y) - 0.4);
          }
          if (Math.abs(gap) > 0.05 && met.has(trees[i]) !== gap < 0) throw Error(`a tree ${gap} m from the line was ${gap < 0 ? "not " : ""}met`);
        });
        // No tree that hides anything is left out.
        let open = 1;
        for (const tree of trees) {
          const seen = tree.visible(eye, target, 0.4);
          if (seen < 1 && !met.has(tree)) throw Error(`a tree that leaves ${seen} was not met`);
          open *= seen;
        }
        expect(Math.abs(all.visible(eye, target, 0.4) - open)).toBeLessThan(1e-3);
      }
    }
  });
  it("does not meet a tree the line passes over", () => {
    const tree = new PlacedSight(sight), [x, z, foot, top, reach] = tree.bounds();
    let visits = 0;
    new SightForest([tree]).each(at(x, top + 20, z), at(x + reach + 40, foot, z), 0.4, () => { visits++; });
    expect(visits).toBe(0);
  });
  it("stops visiting when told to", () => {
    let visits = 0;
    new SightForest([new PlacedSight(sight), new PlacedSight(sight, at(3, 0, 0))]).each(at(-20, 5, 0), at(20, 5, 0), 0.4, () => { visits++; return false; });
    expect(visits).toBe(1);
  });
});

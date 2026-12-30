import { beforeAll, describe, expect, it } from "vitest";
import * as leaf from "../browser/leaf";
import { TreeEngine, type TreeOutput } from "../browser/core";
import { presetById } from "../browser/presets";
import { score, stand, stretched, truth } from "../../scripts/sight-truth.mjs";
import { createSight, PlacedSight, SightForest, visibleThrough, type Point, type Seen, Sight, type SightBlocker } from "./index";
import * as entry from "./index";
import type { Crown } from "./crown";
import { drawnPieces } from "./drawn";
import { measureLeaf } from "./silhouette";

const grow = (id: string, phase?: number, seed?: number): TreeOutput => {
  const family = structuredClone(presetById(id));
  if (phase !== undefined) family.bloom.displayPhase = phase;
  if (seed !== undefined) family.skeleton.seed = seed;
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
  const holds = (tree: TreeOutput, agree: number, error: number) => {
    const s = createSight(tree), got = score(truth(tree, leaf, { lines: 150, rays: 48 }), (eye, target, radius) => s.visible(eye, target, radius));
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
  it("holds for a date palm, whose leaves are longer than a cell", () => holds(grow("date-palm"), 0.95, 0.035));
  it("holds for a cherry in bloom, which hides with its flowers", () => {
    const cherry = grow("yoshino-cherry"), eye = at(-8, 1.7, 0), crown = at(5, 5, 0);
    expect(createSight(cherry).visible(eye, crown, 0.4)).toBeLessThan(createSight({ ...cherry, organ: undefined }).visible(eye, crown, 0.4));
    holds(cherry, 0.9, 0.07);
  });
  // Over five other seeds and 0.6 m, read along the middle line alone as before
  // 27 Dec 2026, a halved birch gave 0.106 and 89 %, an oak 0.117 and 91 %; now
  // 0.056 and 95 %, 0.064 and 95 %. On 28 Dec 2026 the birch's shoots began to
  // hang in curtains, which a grid takes for leaves spread evenly: over six
  // seeds 0.074 and 86 %, and no more than 87 % with twelve rays.
  // The oak, set anew that day, has a fuller crown, and it hangs lower: over 12
  // seeds 0.075 and 88 %, where it had 0.072 and 92 %: more lines end where about
  // half is in view and the answer turns. Twelve trees, so that the bar stands close.
  it.each([["silver-birch", 0.8, 3], ["oregon-white-oak", 0.86, 12]])("holds for a ball wider than a small %s's cells", (id, agree, trees) => {
    const half = at(0.5, 0.5, 0.5), all = Array.from({ length: trees }, (_, i) => i + 1).map(seed => {
      const tree = grow(id, undefined, seed), placed = new PlacedSight(createSight(tree), undefined, undefined, 0.5);
      return score(truth(tree, leaf, { lines: 300, rays: 96, radius: 0.6, scale: half }), (eye, target, radius) => placed.visible(eye, target, radius), 0.6);
    });
    const mean = (of: "agree" | "error") => all.reduce((sum, one) => sum + one[of], 0) / all.length;
    expect(mean("error")).toBeLessThanOrEqual(0.085);
    expect(mean("agree")).toBeGreaterThanOrEqual(agree);
  });
  it("counts no flower at the stalk a cluster hangs from", () => {
    const family = structuredClone(presetById("yoshino-cherry"));
    Object.assign(family, { age: 8 });
    family.bloom.rachis = 0.1;
    const { organ } = engine.build(family, { foliage: true }), stalks = Array.from({ length: organ!.leaves.length / 3 }, (_, i) => organ!.leaves[3 * i + 2] >>> 31 === 1);
    expect(stalks.filter(Boolean).length).toBeGreaterThan(0);
    for (const { areas } of drawnPieces({ organ })) stalks.forEach((stalk, i) => { if (stalk) expect(areas[i]).toBe(0); });
  });
});

describe("a leaf's mean silhouette", () => {
  const square = { positions: Float32Array.of(0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0), indices: Uint32Array.of(0, 1, 2, 0, 2, 3) };
  it("takes a cone's scales as far open as they stand", () => {
    const family = structuredClone(presetById("scots-pine"));
    family.age = 12;
    Object.assign(family.bloom, {
      flowering: 1, florets: 1, rachis: 0, pedicel: 0.006, lasts: 0.05, stagger: 0, fruitSet: 1, ovaryExpansion: 1, petals: 1, stamens: 64, petalody: 1,
      axisGrowth: 1, persistence: 1, fruitRipening: 0.6, fruitHang: 0.4, stamenLength: 0.018, stamenWidth: 0.017, open: 88, displayPhase: (family.bloom.opens + 0.85) % 1,
    });
    const organ = engine.build(family, { foliage: true }).organ!, scales = organ.scales!;
    const area = (open: number) => drawnPieces({ organ: { ...organ, scales: scales.map((v, k) => k % 2 ? open : v) } })[1].areas[0];
    const [shut, half, wide] = [0, 128, 255].map(area);
    expect(shut).toBeGreaterThan(0);
    expect(half).toBeGreaterThan(1.05 * shut);
    expect(wide).toBeGreaterThan(1.05 * half);
    // The petals have fallen.
    expect(drawnPieces({ organ })[0].areas.every(petals => petals === 0)).toBe(true);
  });

  it("keeps a fruit whose scales have fallen", () => {
    const family = structuredClone(presetById("scots-pine"));
    family.age = 12;
    Object.assign(family.bloom, {
      flowering: 1, florets: 1, rachis: 0, pedicel: 0.006, lasts: 0.05, stagger: 0, fruitSet: 1, ovaryExpansion: 1, ovaryElongation: 20, petals: 1, stamens: 64, petalody: 1,
      axisGrowth: 1, persistence: 1, fruitRipening: 0.6, fruitHang: 0.4, stamenLength: 0.018, stamenWidth: 0.017, open: 88, displayPhase: (family.bloom.opens + 0.7) % 1,
    });
    const organ = engine.build(family, { foliage: true }).organ!, scales = organ.scales!;
    const area = (size: number) => drawnPieces({ organ: { ...organ, scales: scales.map((v, k) => k % 2 ? v : size) } }).slice(1).reduce((sum, piece) => sum + piece.areas[0], 0);
    const areas = [0, 64, 128, 192, 254, 255].map(area);
    expect(areas[0]).toBeGreaterThan(0);
    areas.slice(1).forEach((more, i) => expect(more).toBeGreaterThan(areas[i]));
    // The last scale that goes takes no more with it than the ones before.
    expect(areas[5] - areas[4]).toBeLessThan(0.02 * areas[5]);
  });

  it("is half a flat leaf's area, and a quarter of a cube's surface", () => {
    expect(measureLeaf(square).area).toBeCloseTo(0.5, 1);
    const positions = Float32Array.from({ length: 24 }, (_, i) => (Math.floor(i / 3) >> i % 3) & 1);
    const indices = Uint32Array.of(0, 1, 3, 0, 3, 2, 4, 5, 7, 4, 7, 6, 0, 1, 5, 0, 5, 4, 2, 3, 7, 2, 7, 6, 0, 2, 6, 0, 6, 4, 1, 3, 7, 1, 7, 5);
    expect(measureLeaf({ positions, indices }).area).toBeCloseTo(1.5, 1);
  });
  it("leaves out what the outline cuts away", () => {
    const half = { edge: 2, uv: Float32Array.of(0, 0, 1, 0, 1, 1, 0, 1), texels: Uint8Array.from({ length: 16 }, (_, i) => i % 8 === 3 ? 255 : 0) };
    expect(measureLeaf({ ...square, mask: half }).area).toBeCloseTo(0.25, 1);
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
    const reference = { ...birch.foliage!.reference!, min: [Number.NaN, 0, 0] as [number, number, number] };
    expect(() => createSight({ ...birch, foliage: { ...birch.foliage!, reference } })).toThrow("sight: the tree's foliage has a point that is not finite");
    expect(() => createSight(birch, 2)).toThrow("sight: cells");
    const forest: Seen = new SightForest([new PlacedSight(sight)]);
    for (const asked of [sight, new PlacedSight(sight), forest]) {
      expect(() => asked.visible(at(0, Number.NaN, 0), at(1, 1, 1), 0.4)).toThrow("sight: eye and target");
      expect(() => asked.visible(at(0, 0, 0), at(1, Infinity, 1), 0.4)).toThrow("sight: eye and target");
      expect(() => asked.visible(at(0, 0, 0), at(2, Number.NaN, 0), 0.4)).toThrow("sight: eye and target");
      expect(() => asked.visible(at(0, 0, 0), at(1, 1, 1), -1)).toThrow("sight: radius");
    }
    expect(() => new PlacedSight(sight, at(0, 0, Number.NaN))).toThrow("sight: an instance's position");
    for (const bad of [0, -1, Number.NaN, Infinity]) for (const scale of [bad, at(bad, 1, 1), at(1, bad, 1), at(1, 1, bad)]) {
      expect(() => new PlacedSight(sight, undefined, undefined, scale)).toThrow("sight: an instance's scale is above zero and finite");
    }
    expect(() => new PlacedSight(sight, undefined, { x: 0, y: 0, z: 0, w: 2 })).toThrow("sight: an instance's rotation");
  });
});

/** `own` of the tree in the world: scaled, turned by `q`, moved. */
function world(own: Point, q: { x: number; y: number; z: number; w: number }, scale: number | Point, to: Point): Point {
  const s = typeof scale === "number" ? at(scale, scale, scale) : scale, p = at(own.x * s.x, own.y * s.y, own.z * s.z);
  const tx = 2 * (q.y * p.z - q.z * p.y), ty = 2 * (q.z * p.x - q.x * p.z), tz = 2 * (q.x * p.y - q.y * p.x);
  return at(
    to.x + p.x + q.w * tx + q.y * tz - q.z * ty,
    to.y + p.y + q.w * ty + q.z * tx - q.x * tz,
    to.z + p.z + q.w * tz + q.x * ty - q.y * tx);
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
  it("give an even scale one answer, as a number or as a vector", () => {
    const rnd = random(4), half = new PlacedSight(sight, undefined, undefined, 0.5), three = new PlacedSight(sight, to, lean, at(size, size * (1 + 4e-7), size)), one = new PlacedSight(sight, to, lean, size);
    for (let i = 0; i < 200; i++) {
      const eye = at(-10, 1 + 4 * rnd(), 8 * rnd() - 4), target = at(8, 1 + 12 * rnd(), 8 * rnd() - 4);
      // Halving is exact, so the answer is the tree's own to the last bit.
      expect(half.visible(at(eye.x / 2, eye.y / 2, eye.z / 2), at(target.x / 2, target.y / 2, target.z / 2), 0.2)).toBe(sight.visible(eye, target, 0.4));
      const from = world(eye, lean, size, to), there = world(target, lean, size, to);
      expect(three.visible(from, there, 0.4)).toBe(one.visible(from, there, 0.4));
    }
    expect(three.bounds()).toEqual(one.bounds());
  });
  it("take a height and a width of their own: scaled first, then turned", () => {
    const scale = at(0.8, 1.7, 1.2), placed = new PlacedSight(sight, to, lean, scale), rnd = random(5);
    let between = 0;
    for (let i = 0; i < 200; i++) {
      const eye = at(-10, 1 + 4 * rnd(), 8 * rnd() - 4), target = at(8, 1 + 12 * rnd(), 8 * rnd() - 4), own = sight.visible(eye, target, 0);
      expect(placed.visible(world(eye, lean, scale, to), world(target, lean, scale, to), 0)).toBeCloseTo(own, 6);
      if (own > 0.01 && own < 0.99) between++;
    }
    expect(between).toBeGreaterThan(40);
    const here = world(at(1, 6, 1), lean, scale, to);
    for (const radius of [0, 0.4]) expect(placed.visible(here, here, radius)).toBeGreaterThanOrEqual(0);
  });
  describe("see a stretched ball beside one limb and no leaf", () => {
    /** A limb between two points of the tree's own space. */
    const limb = (radius: number, [ax, ay, az]: number[], [bx, by, bz]: number[]): Sight => createSight({
      foliage: { ...birch.foliage!, leaves: new Uint32Array(0) },
      structure: { ...birch.structure!, values: Float64Array.of(ax, ay, az, radius, radius, 0, bx, by, bz, radius, radius, 0), topology: Uint32Array.of(0xffffffff, 0, 0, 0, 0, 0) },
    });
    const upright = { x: 0, y: 0, z: 0, w: 1 }, none = at(0, 0, 0);
    it("as wide across the limb as it is there", () => {
      for (const [stands, own, across] of [[true, limb(0.3, [0, 5, 0], [0, 10, 0]), 0.8], [false, limb(0.3, [0, 5, 0], [5, 5, 0]), 2]] as const) {
        const scale = at(0.8, 2, 0.8), eye = stands ? at(0.25, 7, -11.25) : at(2.5, 5.25, -11.25), target = stands ? at(0.25, 7, 7.5) : at(2.5, 5.25, 7.5), there = own.visible(eye, target, 0.6 / across);
        expect(there).toBeGreaterThan(0.1);
        expect(there).toBeLessThan(0.9);
        expect(new PlacedSight(own, undefined, undefined, scale).visible(world(eye, upright, scale, none), world(target, upright, scale, none), 0.6)).toBeCloseTo(there, 6);
      }
    });
    it("not at all past the limb's end, in a forest or out of it", () => {
      for (const [own, scale, eye, target] of [
        [limb(0.3, [0, 0, 0], [0, 5, 0]), at(1, 2, 1), at(0, 11.3, -9), at(0, 11.3, 1)],
        [limb(0.1, [-0.1, 5, 0], [0.1, 5, 0]), at(1, 0.5, 1), at(0.85, 2.5, -9), at(0.85, 2.5, 1)],
      ] as const) {
        const placed = new PlacedSight(own, undefined, undefined, scale);
        expect(placed.visible(eye, target, 0.6)).toBe(1);
        expect(new SightForest([placed]).visible(eye, target, 0.6)).toBe(1);
      }
    });
    it("the same along the limb itself, however the scene is turned", () => {
      const own = limb(0.09, [0, 5, -1], [0, 5, 1]), scale = at(1, 2, 1), eye = at(0, 5, -10), target = at(0, 5, 10);
      const seen = [0, 0.1, 0.7, 2].map(a => {
        const turn = { x: 0, y: Math.sin(a / 2), z: 0, w: Math.cos(a / 2) };
        return new PlacedSight(own, none, turn, scale).visible(world(eye, turn, scale, none), world(target, turn, scale, none), 0.6);
      });
      expect(seen[0]).toBeLessThan(1);
      for (const other of seen) expect(other).toBeCloseTo(seen[0], 4);
    });
  });
  it("read a limb grown in many steps as the one straight limb it is", () => {
    const limb = (ys: number[], bend = 0): Sight => createSight({
      foliage: { ...birch.foliage!, leaves: new Uint32Array(0) },
      structure: {
        ...birch.structure!,
        values: Float64Array.from(ys.flatMap((y, i) => [i % 2 ? bend : 0, y, 0, 0.3 - 0.02 * y, 0.3 - 0.02 * (ys[i - 1] ?? y), 0])),
        topology: Uint32Array.from(ys.flatMap((_, i) => [i ? i - 1 : 0xffffffff, 0, 0])),
      },
    });
    const whole = limb([0, 8]), steps = limb([0, 1, 2.5, 3, 4.4, 6, 7, 8]), crooked = limb([0, 1, 2, 3, 4, 5, 6, 7, 8], 0.4);
    for (const y of [0.5, 2.7, 5, 7.9, 8.3]) for (const x of [0, 0.3, 0.6]) {
      const ask = (sight: Sight) => sight.visible(at(x, y, -6), at(x, y, 6), 0.5);
      expect(ask(steps)).toBeCloseTo(ask(whole), 9);
    }
    expect(steps.bounds).toEqual(whole.bounds);
    // A bend is not cut off: the line past the straight limb meets the crook.
    expect(whole.visible(at(0.55, 3, -6), at(0.55, 3, 6), 0.05)).toBe(1);
    expect(crooked.visible(at(0.55, 3, -6), at(0.55, 3, 6), 0.05)).toBeLessThan(0.5);
  });
  /** A tree of wood alone: nodes of a parent, a place and the radii at the
   * piece's start and end. */
  const wood = (nodes: [number, number, number, number, number][], cells?: number): Sight => createSight({
    foliage: { ...birch.foliage!, leaves: new Uint32Array(0) },
    structure: {
      ...birch.structure!,
      values: Float64Array.from(nodes.flatMap(([, x, y, start, end]) => [x, y, 0, end, start, 0])),
      topology: Uint32Array.from(nodes.flatMap(([parent]) => [parent < 0 ? 0xffffffff : parent, 0, 0])),
    },
  }, cells);
  it("may be more than a call takes arguments", () => {
    const limbs = Array.from({ length: 150_000 }, (_, i): [number, number, number, number, number] => [0, 1 + i % 500 / 50, 1 + i / 15_000, 0.06, 0.06]);
    const many = wood([[-1, 0, 0, 0.3, 0.3], ...limbs]);
    expect(many.visible(at(5, 5, -6), at(5, 5, 6), 0.05)).toBe(0);
    expect(many.visible(at(-5, 5, -6), at(-5, 5, 6), 0.05)).toBe(1);
  });
  it("add no wood where a limb goes on thinner past a fork", () => {
    // 0.3 to 0.2 m over the first metre, on at 0.1 m beside a branch: the far
    // ends lie on one taper, the wood between does not.
    const fork = wood([[-1, 0, 0, 0.3, 0.3], [0, 0, 1, 0.3, 0.2], [1, 0, 2, 0.1, 0.1], [1, 0.9, 1.1, 0.09, 0.06]]);
    expect(fork.visible(at(0.14, 1.35, -3), at(0.14, 1.35, 3), 0.001)).toBe(1);
  });
  it("are met wherever a wide ball reads their coarser cells", () => {
    // Lines just over a thin stem's top, where half a coarser cell is empty.
    const stem = wood([[-1, 0, 0, 0.02, 0.02], [0, 0, 0.25, 0.02, 0.02]], 9), placed = new PlacedSight(stem, undefined, undefined, at(0.1, 1, 1)), alone = new SightForest([placed]);
    let hidden = 0;
    for (let y = 0.24; y < 0.3; y += 0.002) for (let radius = 0.001; radius < 0.03; radius += 0.0005) {
      const eye = at(-3, y, 0), target = at(0.02, y, 0), seen = placed.visible(eye, target, radius);
      expect(alone.visible(eye, target, radius)).toBe(seen);
      if (seen < 1) hidden++;
    }
    expect(hidden).toBeGreaterThan(100);
  });
  it("hide nothing beside their grid from a wide ball", () => {
    // Six cells a side, all dark. Of the eight rays four pass the grid.
    // The darker two let nothing through that a number between 0 and 1 can say.
    for (const most of [9, 34.39, 40]) {
      const dark: Crown = { cell: 1, origin: new Float64Array(3), side: Int32Array.of(6, 6, 6), bytes: new Uint8Array(216).fill(255), density: Float64Array.from({ length: 256 }, (_, i) => most * (i / 255) ** 2) };
      const bare = new Sight(dark, { nodes: new Float64Array(0), next: new Int32Array(0) });
      expect(bare.visible(at(0.5, 3, -1000), at(0.5, 3, 7), 3.2)).toBeCloseTo(0.5, 6);
    }
  });
  // The mean of five birches, the preset's own seed first: one tree on a few
  // lines misses these bars by chance. Measured on 27 Dec 2026: 0.056 at half
  // the height, where the unscaled trees miss the same lines by 0.064, and
  // 0.038 at twice, where they miss by 0.041.
  it.each([[0.5, 40, 0.07, 0.007], [2, 100, 0.042, 0.003]])("hide a ball as true rays say at %s times the height", (y, lines, error, worse) => {
    const birches = [birch, ...[1, 2, 3, 4].map(seed => grow("silver-birch", undefined, seed))];
    const got = birches.map(tree => stretched(entry, tree, leaf, y, 0.6, { lines, rays: 192 }));
    const mean = (of: "scaled" | "unscaled") => got.reduce((sum, one) => sum + one[of].error, 0) / got.length;
    expect(mean("scaled")).toBeLessThanOrEqual(error);
    expect(mean("scaled") - mean("unscaled")).toBeLessThanOrEqual(worse);
  }, 180_000);
  it("lie within their bounds, uneven and leaning too", () => {
    const own = [...drawnPieces(birch)].flatMap(({ positions: P, areas }) => Array.from(areas, (_, i) => at(P[3 * i], P[3 * i + 1], P[3 * i + 2])));
    const V = birch.structure!.values;
    for (let i = 0; i < V.length; i += 6) for (const [x, y, z] of [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]]) own.push(at(V[i] + x * V[i + 3], V[i + 1] + y * V[i + 3], V[i + 2] + z * V[i + 3]));
    for (const turn of [undefined, lean, { x: Math.SQRT1_2, y: 0, z: 0, w: Math.SQRT1_2 }]) for (const scale of [at(1, 0.5, 1), at(1, 2, 1), at(0.4, 1, 2.5), at(3, 0.7, 0.6)]) {
      const [x, z, foot, top, reach] = new PlacedSight(sight, to, turn, scale).bounds();
      let out = -Infinity, tall = -Infinity;
      for (const p of own) {
        const w = world(p, turn ?? { x: 0, y: 0, z: 0, w: 1 }, scale, to);
        out = Math.max(out, Math.hypot(w.x - x, w.z - z) - reach, foot - w.y, w.y - top);
        tall = Math.max(tall, w.y);
      }
      expect(out).toBeLessThanOrEqual(1e-4);
      // No looser than the tree is large.
      if (!turn) expect(top - tall).toBeLessThan(0.5 * scale.y);
    }
  });
  it("multiply along a line", () => {
    const a = new PlacedSight(sight), b = new PlacedSight(sight, at(14, 0, 1)), eye = at(-9, 8, 4.5), target = at(24, 8, 4.5);
    const both = a.visible(eye, target, 0.4) * b.visible(eye, target, 0.4);
    expect(both).toBeGreaterThan(0);
    expect(both).toBeLessThan(1);
    expect(visibleThrough([a, b], eye, target, 0.4)).toBeCloseTo(both, 12);
    expect(new SightForest([a, b]).visible(eye, target, 0.4)).toBeCloseTo(both, 12);
    expect(new SightForest([]).visible(eye, target, 0.4)).toBe(1);
    // A felled tree left out while asking, as docs/sight.md shows.
    let left = 1;
    new SightForest([a, b]).each(eye, target, 0.4, tree => { if (tree !== a) left *= tree.visible(eye, target, 0.4); });
    expect(left).toBeCloseTo(b.visible(eye, target, 0.4), 12);
  });
});

describe("a forest", () => {
  it("finds exactly the trees a flat list finds, whatever their sizes", () => {
    for (const [count, seed] of [[1, 1], [40, 2], [700, 3]]) {
      const { trees, lines } = stand(entry, [sight], count, seed);
      // One tree that leans, one far larger than the rest, and three uneven.
      trees.push(new PlacedSight(sight, at(9, 0, 22), undefined, at(0.6, 2, 1.5)), new PlacedSight(sight, at(4, 0, 4), { x: 0.3, y: 0.4, z: 0, w: Math.sqrt(0.75) }, at(1, 0.5, 1)), new PlacedSight(sight, at(-6, 0, 14), undefined, at(1, 1.6, 1)));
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
  it("meets a tree an upright line only touches, up or down", () => {
    const tree: SightBlocker = { visible: () => 1, bounds: () => [0, 0, 0, 8, 3] };
    for (const [from, to] of [[12, 4], [4, 12]]) {
      let visits = 0;
      new SightForest([tree]).each(at(3.4, from, 0), at(3.4, to, 0), 0.4, () => { visits++; });
      expect(visits).toBe(1);
    }
  });
  it("takes a rock of a game's own among the trees, and hands it back as it is", () => {
    const rock = { name: "rock", bounds: () => [0, 0, 0, 2, 1.5], visible: () => 0.25 } satisfies SightBlocker & { name: string };
    const tree = new PlacedSight(sight, at(6, 0, 0)), stand = new SightForest([tree, rock]), eye = at(-20, 1.5, 0), target = at(20, 1.5, 0.5), met: (PlacedSight | typeof rock)[] = [];
    stand.each(eye, target, 0.4, thing => { met.push(thing); });
    expect(new Set(met)).toEqual(new Set([tree, rock]));
    expect(stand.visible(eye, target, 0.4)).toBeCloseTo(0.25 * tree.visible(eye, target, 0.4), 12);
    const names: string[] = [];
    new SightForest([rock]).each(eye, target, 0.4, thing => { names.push(thing.name); });
    expect(names).toEqual(["rock"]);
  });
  it("reads the bounds of things that share one buffer", () => {
    const buffer = new Float64Array(5), rocks = [0, 20].map(x => ({ visible: () => 0, bounds: () => { buffer.set([x, 0, 0, 2, 1.5]); return buffer; } }));
    const stand = new SightForest(rocks);
    for (const x of [0, 20]) expect(stand.visible(at(x, 1, -9), at(x, 1, 9), 0.4)).toBe(0);
  });
  it("refuses bounds that are not five finite numbers", () => {
    for (const bounds of [[0, 0, 0, Infinity, 1], [Number.NaN, 0, 0, 1, 1], [0, 0, 0, 1]]) {
      expect(() => new SightForest([{ visible: () => 0, bounds: () => bounds }])).toThrow("sight: the bounds");
    }
  });
  it("stops visiting when told to", () => {
    let visits = 0;
    new SightForest([new PlacedSight(sight), new PlacedSight(sight, at(3, 0, 0))]).each(at(-20, 5, 0), at(20, 5, 0), 0.4, () => { visits++; return false; });
    expect(visits).toBe(1);
  });
});

import { presetById } from "./presets";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { LEAF_WORDS, OREGON_WHITE_OAK, POSE_FLOATS, TELPERION, TreeEngine, deformPoint, type Contact, type Family, type TreeMotion, type TreeOutput } from "telperion";

/* The public motion API through the Wasm engine: limb ids beside the buffers
 * they index, poses under wind and a push, exact rest in calm, refusals by
 * name, and a build without motion left as it was. */
const oak: Family = { ...structuredClone(OREGON_WHITE_OAK), age: 14 };
const ALL = { surface: true, foliage: true, motion: true };

let engine: TreeEngine;
let other: TreeEngine;
beforeAll(async () => { [engine, other] = await Promise.all([TreeEngine.create(), TreeEngine.create()]); });
afterAll(() => { engine.dispose(); other.dispose(); });

/** A sphere 80 % out along the longest bough, pushing across it. */
function push(motion: TreeMotion): Contact {
  const length = (i: number) => 1 / motion.poses()[i * POSE_FLOATS + 3];
  const boughs = motion.limbs.map((limb, i) => ({ limb, i })).filter(({ limb }) => limb.order === 1);
  const { limb } = boughs.reduce((a, b) => (length(b.i) > length(a.i) ? b : a));
  const [b, t] = [limb.baseRest, limb.tipRest];
  const centre = [0, 1, 2].map(k => b[k] + 0.8 * (t[k] - b[k])) as [number, number, number];
  return { centre, radius: 0.5, push: [b[2] - t[2], 0, t[0] - b[0]] };
}

function run(motion: TreeMotion, from: number, frames: number): number {
  let t = from;
  for (let k = 0; k < frames; k++) motion.advance(t += 1 / 60);
  return t;
}

it("keeps ripe fruit and its vertices aligned with the Wasm placement and limb buffers", () => {
  const tree = presetById("yoshino-cherry");
  tree.age = 14;
  Object.assign(tree.bloom, { fruitSet: 1, seasonAdvance: 0.55, rachis: 0, axillaryShare: 0 });
  const organ = engine.build(tree, { foliage: true, motion: true }).organ!;
  expect(organ.coords!.length).toBe(organ.positions.length / 3 * 2);
  expect(organ.coords!.some((x, i) => i % 2 === 0 && x === 2)).toBe(true);
  expect(organ.development!.length).toBe(organ.leaves.length / LEAF_WORDS);
  expect(organ.limbIds!.length).toBe(organ.development!.length);
  expect(organ.development!.every(word => (word & 0xffff) === 0xff00)).toBe(true);
  expect(organ.development!.some(word => word === 0xffffff00)).toBe(true);
});

describe("a tree built with motion", () => {
  let built: TreeOutput;
  let motion: TreeMotion;
  let rest: Float32Array;
  beforeAll(() => {
    built = engine.build(oak, ALL);
    motion = built.motion!;
    rest = motion.poses().slice();
  });

  it("names a limb for every wood vertex and leaf, and every limb at rest", () => {
    const limbs = motion.limbCount;
    expect(limbs).toBeGreaterThan(8);
    expect(rest.length).toBe(limbs * POSE_FLOATS);
    for (const chunk of built.surface!.chunks) {
      expect(chunk.limbIds).toBeInstanceOf(Uint32Array);
      expect(chunk.limbIds!.length).toBe(chunk.positions.length / 3);
      expect(chunk.limbIds!.every(id => id < limbs)).toBe(true);
    }
    const leaves = built.foliage!.limbIds!;
    expect(leaves.length).toBe(built.foliage!.leaves.length / LEAF_WORDS);
    expect(leaves.length).toBeGreaterThan(0);
    expect(leaves.every(id => id < limbs)).toBe(true);
    expect(new Set(leaves).size).toBeGreaterThan(limbs / 8);

    expect(motion.limbs).toHaveLength(limbs);
    expect(motion.limbs[0]).toMatchObject({ parentLimb: -1, order: 0 });
    motion.limbs.forEach((limb, i) => {
      expect(limb.parentLimb).toBeLessThan(i);
      expect(Math.hypot(...limb.tipRest.map((v, k) => v - limb.baseRest[k]))).toBeCloseTo(1 / rest[i * POSE_FLOATS + 3], 4);
      if (limb.parentLimb >= 0) expect([0, motion.limbs[limb.parentLimb].order + 1]).toContain(limb.order);
    });
  });

  it("sways in wind, and returns to its exact rest poses when the wind drops", () => {
    expect(motion.settled()).toBe(true);
    expect(motion.advance(0.5)).toEqual(rest);
    motion.setWind(0.7);
    const poses = motion.advance(0.5 + 1 / 60);
    expect(motion.advance(0.5 + 2 / 60)).toBe(poses);
    run(motion, 0.5 + 2 / 60, 120);
    expect(motion.settled()).toBe(false);
    expect(poses).not.toEqual(rest);
    expect(poses.every(Number.isFinite)).toBe(true);
    expect(motion.poses()).toBe(poses);
    // Surface-rooted trunks ground-anchor below grade (dir[3] < 0): y <= 0 stays stationary in wind.
    expect(poses[15]).toBeLessThan(0);
    const buried = deformPoint(poses, 0, [0.25, -0.05, 0.1]);
    expect(Math.hypot(buried[0] - 0.25, buried[1] + 0.05, buried[2] - 0.1)).toBeLessThan(1e-5);

    motion.setWind(0);
    expect(motion.settled()).toBe(true);
    expect(motion.poses()).toEqual(rest);
  });

  it("bends under a push with its children riding the bough, and springs back to exact rest", () => {
    const contact = push(motion);
    motion.setContacts([contact]);
    let t = run(motion, 10, 90);
    expect(motion.settled()).toBe(false);
    const poses = motion.poses();
    expect(poses).not.toEqual(rest);
    // The cantilever on the CPU is the one the solver composed its children
    // with: every collar sits where its parent's pose carries it.
    motion.limbs.forEach((limb, i) => {
      if (limb.parentLimb < 0) return;
      const carried = deformPoint(poses, limb.parentLimb, limb.baseRest);
      const collar = [...poses.subarray(i * POSE_FLOATS + 4, i * POSE_FLOATS + 7)];
      expect(Math.hypot(...carried.map((v, k) => v - collar[k]))).toBeLessThan(1e-4);
    });
    const tip = motion.limbs.find(limb => limb.baseRest.every((v, k) => Math.abs(v + 0.8 * (limb.tipRest[k] - v) - contact.centre[k]) < 1e-4))!;
    const id = motion.limbs.indexOf(tip);
    const moved = motion.deformPoint(id, tip.tipRest).map((v, k) => v - tip.tipRest[k]);
    const along = moved.reduce((sum, v, k) => sum + v * contact.push[k], 0) / Math.hypot(...contact.push);
    expect(along).toBeGreaterThan(0.02);

    motion.setContacts([]);
    for (let k = 0; k < 6000 && !motion.settled(); k++) motion.advance(t += 1 / 60);
    expect(motion.settled()).toBe(true);
    expect(motion.poses()).toEqual(rest);
    expect(motion.deformPoint(id, tip.tipRest).map((v, k) => v - tip.tipRest[k]).every(d => Math.abs(d) < 1e-5)).toBe(true);
  });

  it("refuses an invalid contact, wind or limb by name and keeps what was set", () => {
    const held = push(motion);
    motion.setContacts([held]);
    expect(() => motion.setContacts([held, { ...held, radius: 0 }])).toThrow("Tree core: contact.radius = 0");
    expect(() => motion.setContacts([{ ...held, centre: [Number.NaN, 0, 0] }])).toThrow("Tree core: contact.centre");
    expect(() => motion.setContacts([{ ...held, push: [0, Number.POSITIVE_INFINITY, 0] }])).toThrow("Tree core: contact.push");
    expect(() => motion.setContacts([{ ...held, centre: [0, 1] as unknown as Contact["centre"] }])).toThrow("contact.centre takes three numbers, not 2");
    expect(() => motion.setContacts([held, { ...held, push: [] as unknown as Contact["push"] }])).toThrow("contact.push takes three numbers, not 0");
    expect(() => motion.setWind(1.5)).toThrow("Tree core: wind.strength = 1.5");
    expect(() => motion.setWind(1 + Number.EPSILON)).toThrow("Tree core: wind.strength = 1.0000000000000002");
    expect(() => motion.setWind(0.5, 1e300)).toThrow("Tree core: wind.direction");
    expect(() => motion.setWind(0.5, 0, -Number.MIN_VALUE)).toThrow("Tree core: wind.gust = -0.000");
    expect(() => motion.setWind(0.5, Number.NaN)).toThrow("Tree core: wind.direction");
    expect(() => motion.setWind(0.5, 0, -1)).toThrow("Tree core: wind.gust = -1");
    expect(() => motion.advance(Number.NaN)).toThrow("Tree core: motion time");
    expect(() => deformPoint(rest, motion.limbCount, [0, 0, 0])).toThrow(`Limb ${motion.limbCount} is outside the ${motion.limbCount} limb poses`);
    expect(() => deformPoint(rest, 0.5, [0, 0, 0])).toThrow("Limb 0.5 is outside");
    run(motion, 200, 30);
    expect(motion.settled()).toBe(false);
    motion.setContacts([]);
  });

  it("ends with the build it belongs to", () => {
    engine.build(oak, { structure: true });
    expect(() => motion.advance(1)).toThrow("this tree's motion is gone");
    expect(() => motion.setWind(0.5)).toThrow("this tree's motion is gone");
    expect(() => motion.setContacts([])).toThrow("this tree's motion is gone");
    const many = Array<Contact>(3000).fill({ centre: [0, 1, 0], radius: 0.5, push: [1, 0, 0] });
    expect(() => motion.setContacts(many)).toThrow("this tree's motion is gone");
    expect(() => motion.setContacts([{ ...many[0], centre: [0, 1] as unknown as Contact["centre"] }])).toThrow("this tree's motion is gone");
    expect(() => motion.settled()).toThrow("this tree's motion is gone");
    expect(() => motion.poses()).toThrow("this tree's motion is gone");
    const next = engine.build(oak, { motion: true }).motion!;
    expect(() => motion.settled()).toThrow("this tree's motion is gone");
    expect(next.settled()).toBe(true);
    engine.release();
    expect(() => next.advance(1)).toThrow("this tree's motion is gone");
  });

  it("holds no instance past its engine: disposed, it says so, and restarted, its motion is gone", async () => {
    const own = await TreeEngine.create();
    const held = own.build(oak, { motion: true }).motion!;
    // A trap replaces the instance; the engine's own path is taken as a trap takes it.
    (own as unknown as { trapped(error: unknown): unknown }).trapped(new WebAssembly.RuntimeError("unreachable"));
    for (const act of [() => held.advance(1), () => held.setWind(0.5), () => held.setContacts([]), () => held.settled(), () => held.poses()]) {
      expect(act).toThrow("Tree core: this tree's motion is gone: its engine restarted after a failed build");
    }
    const next = own.build(oak, { motion: true }).motion!;
    expect(() => held.settled()).toThrow("its engine restarted");
    own.dispose();
    for (const act of [() => next.advance(1), () => next.setWind(0.5), () => next.setContacts([]), () => next.settled(), () => next.poses()]) {
      expect(act).toThrow("Tree engine is disposed");
    }
  });
});

describe("a build without motion", () => {
  it("is the build it was: the same buffers, and nothing of motion on it", () => {
    const plain = other.build(oak, { surface: true, foliage: true });
    const moving = other.build(oak, ALL);
    expect(plain.motion).toBeUndefined();
    expect("limbIds" in plain.foliage!).toBe(false);
    expect(plain.surface!.chunks.every(chunk => !("limbIds" in chunk))).toBe(true);
    expect(Object.keys(plain.diagnostics)).toEqual(Object.keys(moving.diagnostics));
    expect(plain.surface!.chunks.length).toBe(moving.surface!.chunks.length);
    plain.surface!.chunks.forEach((chunk, k) => {
      const { limbIds: _, ...same } = moving.surface!.chunks[k];
      expect(chunk).toEqual(same);
    });
    const { limbIds: _, ...leaves } = moving.foliage!;
    expect(plain.foliage).toEqual(leaves);
  });

  it("refuses a motion flag that is not a boolean", () => {
    expect(() => other.build(oak, { motion: 1 as unknown as boolean })).toThrow("Tree core: output selection: motion takes true or false");
  });
});

describe("flowers", () => {
  it("ride the limb nearest each floret", () => {
    const built = other.build(TELPERION, ALL);
    const florets = built.organ!.limbIds!;
    expect(florets.length).toBe(built.organ!.leaves.length / LEAF_WORDS);
    expect(florets.length).toBeGreaterThan(0);
    expect(florets.every(id => id < built.motion!.limbCount)).toBe(true);
  });
});

it("grows props in Wasm with a bare collar and holds their buried feet in wind", () => {
  const family = structuredClone(oak);
  family.age = 23;
  const roots = family.traits.roots;
  roots.plate = 0;
  roots.aerialPersistence = 1;
  const request = { surface: true, motion: true, structure: true };
  const inactive = engine.build(family, request);
  roots.adventitiousRooting = 1;
  const active = engine.build(family, request);
  expect(active.structure!.values).toEqual(inactive.structure!.values);
  const vertices = (t: TreeOutput) => t.surface!.chunks.reduce((n, c) => n + c.positions.length / 3, 0);
  expect(vertices(active)).toBeGreaterThan(vertices(inactive));
  const motion = active.motion!;
  motion.setWind(1);
  run(motion, 0, 90);
  const poses = motion.poses();
  let checked = 0;
  for (const { positions, limbIds } of active.surface!.chunks) {
    for (let i = 0; i < limbIds!.length; i++) {
      const id = limbIds![i];
      if (positions[3 * i + 1] > 0 || poses[id * POSE_FLOATS + 19] <= 0) continue;
      const p: [number, number, number] = [positions[3 * i], positions[3 * i + 1], positions[3 * i + 2]];
      expect(deformPoint(poses, id, p).every((v, axis) => v === p[axis])).toBe(true);
      checked++;
    }
  }
  expect(checked).toBeGreaterThan(0);
});

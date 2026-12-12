import { expect, test, vi } from "vitest";

import { loadModule } from "../src/browser/module";
import { presetById } from "../src/browser/presets";
import { WebForestRenderer, WebTreeWorker } from "../src/browser/render/telperion_render.js";
import { wire } from "../src/browser/wire";
import type { CrownSummary } from "./landscape-worker";
import { growValley, growthMetrics } from "./landscape-growth";
import type { LandscapeWorkerPool } from "./landscape-pool";

function growBirch(worker: WebTreeWorker, json: string, compete: boolean) {
  worker.clear();
  worker.advanceTreeCoarse(0, json, 8, 1, 0);
  const crown = JSON.parse(worker.takeCrownJson()!) as CrownSummary;
  // The same sapling on the uphill side, in world coordinates.
  const neighbors = compete
    ? JSON.stringify([[0, 0, 0, 0], [[[1, 1, 0, 0.5], crown]]])
    : undefined;
  const mesh = worker.advanceTreeCoarse(0, json, 13, 0.3, 0.014, neighbors);
  return { mesh, summary: JSON.parse(worker.takeCrownJson()!) as CrownSummary };
}

const family = presetById("silver-birch");
family.age = 20;
const json = wire(family);

test("a neighbouring summer crown changes subsequent growth, and clear restores open sky", async () => {
  await loadModule();
  const worker = new WebTreeWorker();
  try {
    const open = growBirch(worker, json, false);
    const shaded = growBirch(worker, json, true);
    expect(Buffer.from(open.mesh).equals(shaded.mesh)).toBe(false);
    expect(open.summary.leaf_area).toBeGreaterThan(0);
    expect(shaded.summary.leaf_area).toBeLessThan(open.summary.leaf_area);
    // The shadow is on +X. The centre shifts at least a millimetre away.
    expect(open.summary.center[0] - shaded.summary.center[0]).toBeGreaterThan(0.001);
    expect(Buffer.from(open.mesh).equals(growBirch(worker, json, false).mesh)).toBe(true);
  } finally {
    worker.free();
  }
});

test("one-shot benchmark growth is deterministic after a shaded session", async () => {
  await loadModule();
  const worker = new WebTreeWorker();
  try {
    const reference = worker.growCoarse(0, json, 0.3, 0.014);
    growBirch(worker, json, true);
    const replay = worker.growCoarse(0, json, 0.3, 0.014);
    expect(Buffer.from(reference).equals(replay)).toBe(true);
    expect(worker.takeCrownJson()).toBeUndefined();
  } finally {
    worker.free();
  }
});

test("a skipped draw cannot hide an annual step, even for the last tree", async () => {
  const tree = { stand: "glade", age: 2, seed: 7, x: 0, y: 0, z: 0, yaw: 0 };
  vi.spyOn(WebForestRenderer, "landscapeSpecsJson").mockReturnValue(JSON.stringify([tree]));
  vi.spyOn(WebForestRenderer, "landscapeNeighborsJson").mockReturnValue("[[]]");
  const metrics = growthMetrics();
  const eligible = new Map<number, { id: number; age: number }>();
  const immature: number[] = [];
  const presented: number[] = [];
  let frames = 0;
  vi.stubGlobal("requestAnimationFrame", (run: FrameRequestCallback) => setImmediate(() => {
    // Suppress the first two draws after year one is packed.
    if (metrics.treesSprouted && !metrics.treesMature) immature.push(eligible.size);
    if (++frames >= 4 && metrics.growthStepsApplied !== metrics.growthStepsPresented) {
      presented.push(metrics.growthStepsApplied);
      metrics.growthStepsPresented = metrics.growthStepsApplied;
    }
    run(performance.now());
  }));
  const pool = {
    size: 1, clear() {}, growFloor: async () => new Uint8Array(),
    advanceTreeCoarse: async () => ({ bytes: new Uint8Array(), crown: {} }),
  } as unknown as LandscapeWorkerPool;
  const renderer = {
    loadLandscapeTerrain() {}, clearUndergrowth() {}, setCinemaGrade() {}, setLandscapeFloorBytes() {},
    needsHeroRefresh: () => false,
    addTreeMeshBytes: () => '{"index":0}', updateTreeMeshBytes() {},
    growthCompactions: () => 0, compactGrowthArenas() {},
  } as unknown as WebForestRenderer;
  try {
    await growValley(Promise.resolve(renderer), pool, 64, () => frames < 10, () => {}, eligible, metrics, true);
    expect(presented).toEqual([1, 2]);
    expect(immature.length).toBeGreaterThan(0);
    expect(immature.every(n => n === 1)).toBe(true);
    expect(eligible.get(0)).toEqual({ id: 0, age: 2 });
  } finally {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  }
});

test("the retained worker refines the current year, including before maturity", async () => {
  await loadModule();
  const worker = new WebTreeWorker();
  try {
    const horizon = wire({ ...family, age: 60 });
    for (const age of [1, 8, 13, 60]) {
      const expected = worker.advanceTreeCoarse(0, horizon, age, 1, 0);
      expect(Buffer.from(worker.refineHero(0)).equals(expected)).toBe(true);
      expect(worker.currentAge(0)).toBe(age);
    }
  } finally {
    worker.free();
  }
});

test("two resident updates share the upload clock and retire sapling packing at maturity", async () => {
  const specs = [12, 13].map((age, seed) => ({ stand: "glade", age, seed, x: seed, y: 0, z: 0, yaw: 0 }));
  vi.spyOn(WebForestRenderer, "landscapeSpecsJson").mockReturnValue(JSON.stringify(specs));
  vi.spyOn(WebForestRenderer, "landscapeNeighborsJson").mockReturnValue("[[],[]]");
  const metrics = growthMetrics();
  let time = 100;
  vi.spyOn(performance, "now").mockImplementation(() => time);
  vi.stubGlobal("requestAnimationFrame", (run: FrameRequestCallback) => setImmediate(() => {
    time += 16;
    metrics.growthStepsPresented = metrics.growthStepsApplied;
    if (time === 132) metrics.lastHeroMs = time; // an ordinary promotion
    run(time);
  }));
  const pool = {
    size: 2, clear() {}, growFloor: async () => new Uint8Array(),
    advanceTreeCoarse: async (_id: number, _family: string, age: number) =>
      ({ bytes: Uint8Array.of(age), crown: {} }),
    refineHero: async () => ({ bytes: Uint8Array.of(13, 1), age: 13 }),
  } as unknown as LandscapeWorkerPool;
  const updates: { id: number; age: number; full: boolean; hero?: Uint8Array; time: number }[] = [];
  const renderer = {
    loadLandscapeTerrain() {}, clearUndergrowth() {}, setCinemaGrade() {}, setLandscapeFloorBytes() {},
    needsHeroRefresh: () => true,
    addTreeMeshBytes: (_bytes: Uint8Array, _family: string, index: number) => JSON.stringify({ index }),
    updateTreeMeshBytes(id: number, bytes: Uint8Array, _family: string, _x: number, _y: number,
      _z: number, _yaw: number, full: boolean, hero?: Uint8Array) {
      updates.push({ id, age: bytes[0], full, hero, time });
    },
    growthCompactions: () => 0, compactGrowthArenas() {},
  } as unknown as WebForestRenderer;
  try {
    const done = await growValley(Promise.resolve(renderer), pool, 64, () => time < 3000,
      () => {}, new Map(), metrics, true);
    expect(done).toBe(true);
    expect(updates).toHaveLength(23);
    for (const [i, step] of updates.entries()) {
      expect(step.time - (updates[i - 1]?.time ?? 132)).toBeGreaterThanOrEqual(45);
      expect(step.full).toBe(step.age < specs[step.id].age);
    }
    expect(updates.find(u => u.id === 0 && u.age === 12)?.hero).toEqual(Uint8Array.of(12));
    expect(updates.find(u => u.id === 1 && u.age === 13)?.hero).toEqual(Uint8Array.of(13, 1));
  } finally {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  }
});

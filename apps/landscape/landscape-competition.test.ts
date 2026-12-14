import { expect, test, vi } from "vitest";

import { loadModule } from "@telperion/render/module";
import { presetById } from "telperion/presets";
import { WebForestRenderer, WebTreeWorker } from "@telperion/render/bindings";
import { wire } from "telperion/internal/wire";
import type { CrownSummary, PackRequest } from "./landscape-worker";
import {
  ForestGrowth, growValley, growthMetrics, packInterval,
  type GrowingTree, type GrowthRenderer,
} from "./landscape-growth";
import type { LandscapeWorkerPool, Neighborhood } from "./landscape-pool";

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

test("simulation-only years grow the same tree and pack the same bytes as years drawn on the way", async () => {
  await loadModule();
  const [drawn, stepped, packed] = [new WebTreeWorker(), new WebTreeWorker(), new WebTreeWorker()];
  try {
    let neighbors: string | undefined;
    for (let age = 1; age <= 14; age++) {
      drawn.advanceTreeCoarse(0, json, age, 0.3, 0.014, neighbors);
      const crown = drawn.takeCrownJson()!;
      // No mesh is built here, and none below except where it is compared.
      expect(stepped.stepTreeYear(0, json, age, neighbors)).toBe(crown);
      expect(packed.stepTreeYear(0, json, age, neighbors)).toBe(crown);
      expect(stepped.currentAge(0)).toBe(age);
      if (age % 3 === 0) packed.packTree(0, 1, 0, true);
      // From the eighth summer on, the same sapling shades it from uphill.
      if (age === 8) neighbors = JSON.stringify([[0, 0, 0, 0], [[[1, 1, 0, 0.5], JSON.parse(crown)]]]);
    }
    const bytes = stepped.packTree(0, 0.3, 0.014, false);
    expect(bytes.length).toBeGreaterThan(1000);
    expect(Buffer.from(bytes).equals(packed.packTree(0, 0.3, 0.014, false))).toBe(true);
    expect(Buffer.from(bytes).equals(drawn.packTree(0, 0.3, 0.014, false))).toBe(true);
    expect(Buffer.from(stepped.refineHero(0)).equals(drawn.refineHero(0))).toBe(true);
  } finally {
    for (const worker of [drawn, stepped, packed]) worker.free();
  }
});

/** A pool whose crowns name their tree and year. A summer takes `frames`
 * frames, so with two the forest is seen growing as a browser shows it,
 * and starts once `gate` lets it. */
function fakePool(frames = 0, gate: (age: number) => unknown = () => {}) {
  const log: { id: number; age: number; near?: Neighborhood; pack?: PackRequest }[] = [];
  const ages = new Map<number, number>();
  return {
    log, size: 2, heroSource: null, clear() {}, assign() {}, growFloor: async () => new Uint8Array(),
    stepTree: async (id: number, _family: string, age: number, near?: Neighborhood, pack?: PackRequest) => {
      log.push({ id, age, near, pack });
      await gate(age);
      for (let i = 0; i < frames; i++) await new Promise(setImmediate);
      ages.set(id, age);
      return {
        crown: { leaf_area: id * 100 + age } as CrownSummary, age,
        packed: pack && Uint8Array.of(age), hero: pack?.hero ? Uint8Array.of(age, 1) : undefined,
      };
    },
    refineNow: async (id: number) => ({ bytes: Uint8Array.of(ages.get(id)!, 1), age: ages.get(id)! }),
  };
}

/** A forest that shows whatever it is given and names a tree by where it
 * stands; `scales` is its view of the trees in the order they sprouted. */
function fakeForest(scales: number[]) {
  const shown: { id: number; age: number; hero?: Uint8Array | null }[] = [];
  const stands: number[] = [];
  const renderer: GrowthRenderer = {
    addPackedTree: (packed, _family, x) => (shown.push({ id: x, age: packed[0] }), stands.push(x) - 1),
    updatePackedTree: (id, packed, hero) => void shown.push({ id: stands[id], age: packed[0], hero }),
    needsHeroRefresh: () => false,
    viewScales: () => Float32Array.from(scales),
  };
  return { renderer, shown };
}

const row = (horizons: number[], spacing = 10) => horizons.map<GrowingTree>((horizon, id) =>
  ({ family: `{${id}}`, placement: [id * spacing, 0, 0, 0], horizon }));

/** Runs frames, each presenting what the one before applied, until `done`. */
async function present(growth: ForestGrowth, metrics: ReturnType<typeof growthMetrics>, done: () => boolean) {
  for (let frame = 0; !done(); frame++) {
    if (frame > 500) throw new Error("growth did not settle");
    await new Promise(setImmediate);
    metrics.growthStepsPresented = metrics.growthStepsApplied;
    growth.frame();
  }
}

test("a far tree is shown every fourth year and a near one every year, on the same simulation", async () => {
  expect([40, 12, 11.9, 6, 5.9, 3, 2.9, 0.1, 0].map(packInterval)).toEqual([1, 1, 2, 2, 3, 3, 4, 4, 4]);
  const grow = async (scales: number[]) => {
    const pool = fakePool(2);
    const metrics = growthMetrics();
    const { renderer, shown } = fakeForest(scales);
    const growth = new ForestGrowth(pool, row([13, 13, 9]), [[1], [0, 2], [1]], metrics, new Map());
    growth.attach(renderer);
    growth.growTo(13);
    await present(growth, metrics, () => metrics.growthStepsPresented === 35);
    return { steps: pool.log, shown, metrics };
  };
  const near = await grow([20, 20, 20]);
  const mixed = await grow([20, 0.5, 0]);
  const years = (run: typeof near, id: number) => run.shown.filter(s => s.id === id * 10).map(s => s.age);
  expect(years(near, 1)).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
  expect(years(mixed, 0)).toEqual(years(near, 0));
  // A tree has no place in the view until it stands in the forest, so its
  // second year was packed before its first was seen; from there, each fourth.
  expect(years(mixed, 1)).toEqual([1, 2, 6, 10, 13]);
  expect(years(mixed, 2)).toEqual([1, 2, 6, 9]);
  // What was shown changed nothing that grew: every tree took every year,
  // under the crowns its neighbours had the year before.
  const sim = (run: typeof near) => run.steps.map(({ id, age, near }) => ({ id, age, near }));
  expect(sim(mixed)).toEqual(sim(near));
  expect(near.steps).toHaveLength(13 + 13 + 9);
  for (const { id, age, near: sent } of near.steps) {
    const expected = (id === 1 ? [0, 2] : [1]).map(j => j * 100 + Math.min(age - 1, j === 2 ? 9 : 13));
    expect(sent?.[1].map(([, crown]) => crown.leaf_area) ?? []).toEqual(age === 1 ? [] : expected);
  }
  expect(near.metrics.growthStepsSimulated).toBe(35);
  expect(mixed.metrics.growthStepsApplied).toBe(35);
  expect(mixed.metrics.packsApplied).toBe(13 + 5 + 4);
  expect(mixed.metrics.treesMature).toBe(3);
});

test("workers that outrun the screen leave years unpacked, never unsimulated", async () => {
  const pool = fakePool();
  const metrics = growthMetrics();
  const { renderer, shown } = fakeForest([20]);
  const growth = new ForestGrowth(pool, row([30]), [[]], metrics, new Map());
  growth.attach(renderer);
  growth.growTo(30);
  await present(growth, metrics, () => metrics.growthStepsPresented === 30);
  expect(pool.log.map(step => step.age)).toEqual(Array.from({ length: 30 }, (_, i) => i + 1));
  // Two years may wait for the screen; the last one always joins them.
  expect(shown.map(s => s.age)).toEqual([1, 2, 30]);
});

test("a tree planted later takes the forest's years at its own age", async () => {
  const pool = fakePool();
  const metrics = growthMetrics();
  const { renderer, shown } = fakeForest([20, 20]);
  const trees = row([40, 40]).map((tree, id) => ({ ...tree, planted: id * 10 }));
  const growth = new ForestGrowth(pool, trees, [[1], [0]], metrics, new Map());
  growth.attach(renderer);
  growth.growTo(12, "jump");
  await present(growth, metrics, () => metrics.growthStepsPresented === 14);
  expect(pool.log.filter(step => step.id === 1).map(step => step.age)).toEqual([1, 2]);
  expect(pool.log.filter(step => step.id === 0)).toHaveLength(12);
  // The sapling first met its neighbour as that stood in the forest's tenth year.
  expect(pool.log.find(step => step.id === 1)?.near?.[1][0][1].leaf_area).toBe(10);
  expect(shown).toEqual([{ id: 0, age: 12 }, { id: 10, age: 2 }]);
});

test("a jump shows only its last year, and a disturbed neighbourhood first and every year after", async () => {
  const pool = fakePool(2);
  const metrics = growthMetrics();
  const { renderer, shown } = fakeForest([1, 1, 1, 1]);
  // Trees 2 and 3 stand within 25 m of the felling at x = 75; 0 and 1 do not.
  const growth = new ForestGrowth(pool, row([40, 40, 40, 40], 30), [[1], [0], [3], [2]], metrics, new Map());
  growth.attach(renderer);
  const settle = (year: number) => present(growth, metrics, () => metrics.growthStepsPresented === 4 * year);
  growth.growTo(20, "jump");
  await settle(20);
  expect(shown.map(s => s.age)).toEqual([20, 20, 20, 20]);
  expect(pool.log).toHaveLength(80);
  expect(pool.log.filter(step => step.pack).map(step => step.age)).toEqual([20, 20, 20, 20]);
  shown.length = 0;
  growth.disturb(75, 0);
  growth.growTo(25, "jump");
  await settle(25);
  expect(pool.log.slice(80, 84).map(step => step.id)).toEqual([2, 3, 0, 1]);
  expect(shown).toEqual([60, 90, 0, 30].map(id => ({ id, age: 25, hero: undefined })));
  shown.length = 0;
  growth.growTo(34);
  await settle(34);
  // Disturbed at year 20 for DISTURBED_YEARS (10): annual packs stay active
  // inclusively through year 30, then revert to the 4-year far-ridge cadence.
  expect(shown.filter(s => s.id >= 60).map(s => s.age)).toEqual([26, 26, 27, 27, 28, 28, 29, 29, 30, 30, 34, 34]);
  expect(shown.filter(s => s.id < 60).map(s => s.age)).toEqual([29, 29, 33, 33, 34, 34]);
});

test("a skipped draw cannot hide a shown year, even for the last tree", async () => {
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
  const sprouted = Promise.withResolvers<void>();
  // The second summer starts once the first is in the forest, unseen.
  const pool = fakePool(0, age => age === 2 && sprouted.promise) as unknown as LandscapeWorkerPool;
  const updates: number[] = [];
  const renderer = {
    loadLandscapeTerrain() {}, clearUndergrowth() {}, setCinemaGrade() {}, setLandscapeFloorBytes() {},
    needsHeroRefresh: () => false, viewScales: () => new Float32Array(1),
    addPackedTree: () => (sprouted.resolve(), 0),
    updatePackedTree: (_id: number, packed: Uint8Array) => void updates.push(packed[0], frames),
    growthCompactions: () => 1, compactGrowthArenas() {},
  } as unknown as WebForestRenderer;
  try {
    await growValley(Promise.resolve(renderer), pool, 64, () => frames < 10, () => {}, eligible, metrics, true);
    expect(presented).toEqual([1, 2]);
    // Year two was ready from the first frames and waited for year one's draw.
    expect(updates).toEqual([2, 4]);
    expect(immature.length).toBeGreaterThan(0);
    expect(immature.every(n => n === 1)).toBe(true);
    expect(eligible.get(0)).toEqual({ id: 0, age: 2 });
    expect(metrics.compactions).toBe(1);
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

test("resident updates share the upload clock, carry their year's Hero and retire sapling packing at maturity", async () => {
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
  const fake = fakePool(2);
  const pool = fake as unknown as LandscapeWorkerPool;
  const updates: { id: number; age: number; hero?: Uint8Array; time: number }[] = [];
  const renderer = {
    loadLandscapeTerrain() {}, clearUndergrowth() {}, setCinemaGrade() {}, setLandscapeFloorBytes() {},
    needsHeroRefresh: () => true, viewScales: () => Float32Array.of(20, 20),
    addPackedTree: (_bytes: Uint8Array, _family: string, index: number) => index,
    updatePackedTree(id: number, bytes: Uint8Array, hero?: Uint8Array) {
      updates.push({ id, age: bytes[0], hero, time });
    },
    growthCompactions: () => 1, compactGrowthArenas() {},
  } as unknown as WebForestRenderer;
  try {
    const done = await growValley(Promise.resolve(renderer), pool, 64, () => time < 9000,
      () => {}, new Map(), metrics, true);
    expect(done).toBe(true);
    expect(updates.length).toBeGreaterThan(4);
    expect(metrics.heroRefreshes).toBe(updates.length);
    for (const [i, step] of updates.entries()) {
      expect(step.time - (updates[i - 1]?.time ?? 132)).toBeGreaterThanOrEqual(45);
      expect(step.hero).toEqual(Uint8Array.of(step.age, 1));
    }
    for (const id of [0, 1]) {
      const years = updates.filter(u => u.id === id).map(u => u.age);
      expect(years).toEqual([...years].sort((a, b) => a - b));
      expect(years.at(-1)).toBe(specs[id].age);
    }
    // Every twig is far wood only while the tree is a sapling still growing.
    expect(fake.log.length).toBe(25);
    for (const { id, age, pack } of fake.log) {
      if (pack) expect(pack.fullWood).toBe(age <= 12 && age < specs[id].age);
      if (age === specs[id].age) expect(pack).toMatchObject({ foliagePrefix: age <= 12 ? 1 : 0.3 });
    }
  } finally {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  }
});

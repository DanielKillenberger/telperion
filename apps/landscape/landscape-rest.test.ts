import { afterEach, expect, it, vi } from "vitest";
import { loadModule } from "@telperion/render/module";
import { WebTreeWorker } from "@telperion/render/bindings";
import { presetById } from "telperion/presets";
import { wire } from "telperion/internal/wire";
import { ForestGrowth, growthMetrics, type GrowthRenderer } from "./landscape-growth";
import { LandscapeWorkerPool, type Neighborhood } from "./landscape-pool";
import type { CrownSummary, WorkerRequest, WorkerResponse } from "./landscape-worker";

/** The page's own worker script, run on this thread. */
class InlineWorker {
  onmessage!: (event: { data: WorkerResponse }) => void;
  static script: (event: { data: WorkerRequest }) => void;
  /** Says after every job that its memory is far too large. */
  static swollen = false;
  static taken = 0;
  postMessage(data: WorkerRequest) {
    vi.stubGlobal("postMessage", (reply: WorkerResponse) => {
      if (reply.type === "taken") InlineWorker.taken++;
      this.onmessage({ data: "spare" in reply && InlineWorker.swollen ? { ...reply, spare: Infinity } : reply });
    });
    InlineWorker.script({ data });
  }
  terminate() {}
}

afterEach(() => {
  vi.unstubAllGlobals();
  InlineWorker.swollen = false;
});

/** Workers that run the page's own script here. */
async function inlineWorkers() {
  await loadModule();
  await import("./landscape-worker");
  InlineWorker.script = (globalThis as unknown as { onmessage: typeof InlineWorker.script }).onmessage;
  vi.stubGlobal("Worker", InlineWorker);
}

it("a tree let go and grown again, or moved after every job, is the tree that was kept", async () => {
  await inlineWorkers();
  const pack = { fullWood: false, passing: false, hero: true };
  for (const [id, preset] of (["silver-birch", "european-beech", "oregon-white-oak", "norway-spruce"] as const).entries()) {
    const family = presetById(preset);
    family.skeleton.seed = 40 + id;
    family.age = 28;
    const json = wire(family);
    // A neighbour that grows beside it, so every year's shade differs.
    const crown = (age: number): CrownSummary =>
      ({ center: [0, 0.3 * age, 0], radius: 0.1 * age, half_height: 0.25 * age, leaf_area: 3 * age, extinction_k: 0.5 });
    const near = (age: number): Neighborhood => [[0, 0, 0, 0.4], [[[3, 0, 1, 1.1], crown(age)]]];
    const grow = async (rests: boolean, moves = false) => {
      InlineWorker.swollen = moves;
      const pool = new LandscapeWorkerPool(1);
      pool.clear(); // the script outlives its worker here
      const seen: Uint8Array[] = [];
      const years = async (from: number, to: number) => {
        for (let age = from; age <= to; age++) await pool.stepTree(id, json, age, age > 1 ? near(age - 1) : undefined);
      };
      const look = async () => {
        const { age, packed, hero } = await pool.packYear(id, pack);
        if (rests) pool.rest(id);
        const refined = await pool.refineHero(id);
        expect(refined.age).toBe(age);
        seen.push(packed, hero!, refined.bytes);
      };
      await years(1, 18);
      await look();
      await years(19, 28);
      await look();
      pool.dispose();
      return seen;
    };
    const [kept, again] = [await grow(false), await grow(true)];
    const before = InlineWorker.taken, moved = await grow(false, true);
    expect(InlineWorker.taken - before).toBeGreaterThanOrEqual(28);
    expect(kept).toHaveLength(6);
    for (const other of [again, moved]) {
      kept.forEach((bytes, i) => expect(Buffer.from(bytes).equals(other[i]), `${preset}, part ${i}`).toBe(true));
    }
  }
}, 60_000);

it("shows a tree felled while its last year is out at that year", async () => {
  await inlineWorkers();
  const pool = new LandscapeWorkerPool(1);
  const placed = new Map<number, { id: number; age: number }>();
  const metrics = growthMetrics();
  const tree = { family: wire(presetById("silver-birch")), placement: [0, 0, 0, 0] as [number, number, number, number], horizon: 30 };
  const growth = new ForestGrowth(pool, [tree], [[]], metrics, placed);
  const renderer: GrowthRenderer = {
    addPackedTree: () => 0, updatePackedTree() {}, stageHero: () => true, needsHeroRefresh: () => false,
    viewScales: () => Float32Array.of(1),
  };
  growth.attach(renderer);
  // It is felled once its last year, that year's pack and its release are queued.
  const step = pool.stepTree.bind(pool);
  const simulated: number[] = [];
  pool.stepTree = (id, family, age, near) => {
    if (age === 14) queueMicrotask(() => { simulated.push(metrics.growthStepsSimulated); growth.fellTree(0); });
    return step(id, family, age, near);
  };
  growth.growTo(14);
  for (let frame = 0; placed.get(0)?.age !== 14 && frame < 500; frame++) {
    await new Promise(setImmediate);
    metrics.growthStepsPresented = metrics.growthStepsApplied;
    growth.frame();
  }
  expect(simulated).toEqual([13]);
  expect(placed.get(0)).toEqual({ id: 0, age: 14 });
  growth.stop();
  pool.dispose();
});

it("refines a tree grown whole, and let go since, as the worker that grew it would", async () => {
  await inlineWorkers();
  const pool = new LandscapeWorkerPool(1);
  const keeps = new WebTreeWorker();
  for (const [id, preset] of (["silver-birch", "european-beech", "oregon-white-oak", "norway-spruce"] as const).entries()) {
    const family = presetById(preset);
    family.skeleton.seed = 60 + id;
    family.age = 18;
    const json = wire(family);
    const packed = await pool.growPacked(id, json);
    expect(Buffer.from(packed).equals(keeps.growPacked(id, json)), preset).toBe(true);
    const { bytes, age } = await pool.refineHero(id);
    expect(Buffer.from(bytes).equals(keeps.refineHero(id)), preset).toBe(true);
    expect(age).toBe(keeps.currentAge(id));
  }
  keeps.free();
  pool.dispose();
}, 60_000);

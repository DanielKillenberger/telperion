/* Worker-side growth of the 256-tree valley, without a GPU: the real
 * scheduler (`ForestGrowth`, `growValley`), the real pool and the real Wasm
 * workers on node threads, placing into a forest that only counts bytes.
 * What it leaves out is the render thread's copy into the arenas and the
 * frame itself, so its times are a floor for the browser's, not the proof. */
import { writeFileSync } from "node:fs";
import { Worker as NodeWorker } from "node:worker_threads";
import { expect, test, vi } from "vitest";

import { loadModule } from "@telperion/render/module";
import { WebForestRenderer } from "@telperion/render/bindings";
import { presetById } from "telperion/presets";
import { wire } from "telperion/internal/wire";
import {
  ForestGrowth, growValley, growthMetrics, type GrowingTree,
} from "../../../../apps/landscape/landscape-growth";
import { LandscapeWorkerPool, type Placement } from "../../../../apps/landscape/landscape-pool";
import {
  applySlopeRootRetraction, STAND_PRESET, type LandscapeTreeSpec,
} from "../../../../apps/landscape/landscape-tour";
import type { CrownSummary } from "../../../../apps/landscape/landscape-worker";

const COUNT = 256;
const FRAME_MS = 16;

/** A browser `Worker` over a node thread. */
class ThreadWorker {
  onmessage: ((event: { data: unknown }) => void) | null = null;
  onerror: ((event: { message: string }) => void) | null = null;
  private readonly thread = new NodeWorker(new URL("./bench-worker.mjs", import.meta.url));
  constructor() {
    this.thread.on("message", (data) => this.onmessage?.({ data }));
    this.thread.on("error", (error) => this.onerror?.({ message: error.message }));
  }
  postMessage(message: unknown) { this.thread.postMessage(message); }
  terminate() { void this.thread.terminate(); }
}

/** A forest that takes every packed year and keeps only its size. */
function countingForest(scale: number) {
  const stats = { bytes: 0, packs: 0, largest: 0 };
  const take = (packed: Uint8Array) => {
    stats.bytes += packed.length;
    stats.packs++;
    stats.largest = Math.max(stats.largest, packed.length);
  };
  let trees = 0;
  const positions: [number, number][] = [];
  const updatedIds = new Set<number>();
  const renderer = {
    clear() {}, loadLandscapeTerrain() {}, clearUndergrowth() {}, setCinemaGrade() {},
    setLandscapeFloorBytes() {}, compactGrowthArenas() {}, growthCompactions: () => 1,
    needsHeroRefresh: () => false,
    viewScales: () => new Float32Array(trees).fill(scale),
    addPackedTree: (packed: Uint8Array, _family: string, x: number, _y: number, z: number) => {
      take(packed);
      positions.push([x, z]);
      return trees++;
    },
    updatePackedTree: (id: number, packed: Uint8Array) => {
      take(packed);
      updatedIds.add(id);
    },
  } as unknown as WebForestRenderer;
  return { renderer, stats, positions, updatedIds };
}

function valley() {
  const specs = JSON.parse(WebForestRenderer.landscapeSpecsJson(COUNT)) as LandscapeTreeSpec[];
  const neighbors = JSON.parse(WebForestRenderer.landscapeNeighborsJson(COUNT, 25, 8)) as number[][];
  const family = (spec: LandscapeTreeSpec, age: number) => {
    const family = presetById(STAND_PRESET[spec.stand].presetId);
    family.skeleton.seed = spec.seed;
    family.age = age;
    applySlopeRootRetraction(family, spec);
    return wire(family);
  };
  const lastYear = Math.max(...specs.map((spec) => spec.age));
  return { specs, neighbors, family, lastYear, steps: specs.reduce((sum, spec) => sum + spec.age, 0) };
}

/** The valley grown by `growValley`, every frame presented 16 ms apart. */
async function grown(workers: number, scale: number) {
  const pool = new LandscapeWorkerPool(workers);
  const metrics = growthMetrics();
  const { renderer, stats } = countingForest(scale);
  vi.stubGlobal("requestAnimationFrame", (run: FrameRequestCallback) => setTimeout(() => {
    metrics.growthStepsPresented = metrics.growthStepsApplied;
    run(performance.now());
  }, FRAME_MS));
  try {
    const done = await growValley(
      Promise.resolve(renderer), pool, COUNT, () => true, () => {}, new Map(), metrics, true,
    );
    expect(done).toBe(true);
    expect(metrics.treesMature).toBe(COUNT);
  } finally {
    pool.dispose();
  }
  return {
    workers, pxPerMetre: scale,
    growthS: +(metrics.growthMs / 1000).toFixed(2), firstTreeMs: Math.round(metrics.firstTreeMs),
    simulated: metrics.growthStepsSimulated, packs: metrics.packsApplied,
    applyMs: Math.round(metrics.packMs),
    transferredMb: +(stats.bytes / 2 ** 20).toFixed(1), largestPackMb: +(stats.largest / 2 ** 20).toFixed(2),
  };
}

/** The path this replaces, as far as its workers go: every tree's mesh,
 * every year, in the old wire, six workers. The render thread's decode and
 * pack of each one, which was most of its 94 s, is not run here. */
async function meshesEveryYear(workers: number) {
  const { specs, neighbors, family, lastYear } = valley();
  const threads = Array.from({ length: workers }, () => new ThreadWorker());
  const waiting = new Map<number, (reply: { buffer: ArrayBuffer; crown: CrownSummary }) => void>();
  for (const thread of threads) {
    thread.onmessage = ({ data }) => {
      const reply = data as { jobId: number; buffer: ArrayBuffer; crown: CrownSummary; message?: string };
      if (reply.message) throw new Error(reply.message);
      waiting.get(reply.jobId)!(reply);
    };
  }
  const families = specs.map((spec) => family(spec, spec.age));
  const placements = specs.map<Placement>(({ x, y, z, yaw }) => [x, y, z, yaw]);
  const crowns: CrownSummary[] = [];
  let bytes = 0;
  let jobId = 0;
  const started = performance.now();
  for (let year = 1; year <= lastYear; year++) {
    const replies = specs.flatMap((spec, id) => {
      if (spec.age < year) return [];
      const nearby = neighbors[id].filter((j) => crowns[j]);
      const neighborJson = nearby.length
        ? JSON.stringify([placements[id], nearby.map((j) => [placements[j], crowns[j]])]) : undefined;
      const job = ++jobId;
      threads[id % workers].postMessage({
        type: "advance", jobId: job, specId: id, familyJson: families[id], targetAge: year, neighborJson,
      });
      return [new Promise<void>((resolve) => waiting.set(job, ({ buffer, crown }) => {
        bytes += buffer.byteLength;
        crowns[id] = crown;
        resolve();
      }))];
    });
    await Promise.all(replies);
  }
  const growthS = +((performance.now() - started) / 1000).toFixed(2);
  for (const thread of threads) thread.terminate();
  return { workers, growthS, meshes: jobId, transferredMb: +(bytes / 2 ** 20).toFixed(1) };
}

/** The mature valley with five more years in every tree, a felling in it,
 * and the `+5 yr` step that follows: all five years, one pack each. */
async function fiveYearsAfterAFelling(workers: number) {
  const { specs, neighbors, family, lastYear } = valley();
  const trees = specs.map<GrowingTree>((spec) => ({
    family: family(spec, spec.age + 5), placement: [spec.x, spec.y, spec.z, spec.yaw],
    horizon: spec.age + 5, planted: lastYear - spec.age,
  }));
  const pool = new LandscapeWorkerPool(workers);
  const metrics = growthMetrics();
  const { renderer, stats, positions, updatedIds } = countingForest(1);
  const growth = new ForestGrowth(pool, trees, neighbors, metrics, new Map());
  growth.attach(renderer);
  const shown = async (steps: number) => {
    while (metrics.growthStepsPresented < steps) {
      await new Promise((resolve) => setTimeout(resolve, FRAME_MS));
      metrics.growthStepsPresented = metrics.growthStepsApplied;
      growth.frame();
    }
  };
  const mature = specs.reduce((sum, spec) => sum + spec.age, 0);
  try {
    growth.growTo(lastYear, "jump");
    await shown(mature);
    const before = { ...stats };
    const felled = specs[0];
    const clearingTreeIds = positions
      .map(([x, z], id) => ({ x, z, id }))
      .filter(({ x, z }) => Math.hypot(x - felled.x, z - felled.z) <= 25)
      .map(({ id }) => id);
    updatedIds.clear();
    growth.disturb(felled.x, felled.z);
    const started = performance.now();
    const seconds = () => +((performance.now() - started) / 1000).toFixed(2);
    growth.growTo(lastYear + 5, "jump");
    // Wait until EVERY disturbed clearing tree has applied and presented its +5 yr pack.
    while (!clearingTreeIds.every((id) => updatedIds.has(id))) {
      await new Promise((resolve) => setTimeout(resolve, 4));
      metrics.growthStepsPresented = metrics.growthStepsApplied;
      growth.frame();
    }
    await new Promise((resolve) => setTimeout(resolve, FRAME_MS));
    metrics.growthStepsPresented = metrics.growthStepsApplied;
    const clearingS = seconds();
    await shown(mature + 5 * COUNT);
    return {
      workers, treesBesideTheFelling: clearingTreeIds.length, clearingS, forestS: seconds(),
      simulated: metrics.growthStepsSimulated - mature, packs: stats.packs - before.packs,
      transferredMb: +((stats.bytes - before.bytes) / 2 ** 20).toFixed(1),
    };
  } finally {
    pool.dispose();
  }
}

test("worker-side growth of the 256-tree valley", async () => {
  await loadModule();
  vi.stubGlobal("Worker", ThreadWorker);
  const { steps, lastYear } = valley();
  const result = {
    machine: { threads: navigator.hardwareConcurrency, node: process.version },
    valley: { trees: COUNT, annualSteps: steps, lastYear },
    meshesEveryYear: await meshesEveryYear(6),
    // 20 px a metre is the foreground cadence, 0 the far ridge's.
    packedEveryYear: [await grown(6, 20), await grown(12, 20), await grown(24, 20)],
    packedEveryFourthYear: [await grown(12, 0), await grown(24, 0)],
    fiveYearsAfterAFelling: [await fiveYearsAfterAFelling(12), await fiveYearsAfterAFelling(24)],
  };
  console.log(JSON.stringify(result, null, 1));
  writeFileSync(new URL("../worker-bench.json", import.meta.url), `${JSON.stringify(result, null, 1)}\n`);
});

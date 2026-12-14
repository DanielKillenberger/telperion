// Live 12-species worker-side growth benchmark for Living Forest (apps/world/palette.json):
// measures firstSproutMs, maturity256Sec (Year 1 -> Year 25), and clearingStep5YrSec
// (Year 25 -> Year 30 after felling tree 0, tracking all specific clearing IDs within 25 m).
import { writeFileSync, mkdirSync } from "node:fs";
import { Worker as NodeWorker } from "node:worker_threads";
import { expect, test, vi } from "vitest";
import { loadModule } from "@telperion/render/module";
import { WebForestRenderer } from "@telperion/render/bindings";
import { presetById } from "telperion/presets";
import { wire } from "telperion/internal/wire";
import { ForestGrowth, growthMetrics, type GrowingTree } from "../apps/landscape/landscape-growth";
import { LandscapeWorkerPool } from "../apps/landscape/landscape-pool";
import { applySlopeRootRetraction, sampleSplinePose, type LandscapeTreeSpec } from "../apps/landscape/landscape-tour";
import palette from "../apps/world/palette.json";

const COUNT = 256;
const GOAL_YEAR = 25;
const WORKERS = 12;
const FRAME_MS = 16;
const COARSE = { foliagePrefix: 0.15, minWoodRadius: 0.03 };
const HALF_FOV = (38 / 2) * (Math.PI / 180);
const ASPECT = 16 / 9;
const WORKER_SCRIPT = new URL("./world-growth-worker.mjs", import.meta.url);

class ThreadWorker {
  private readonly inner: NodeWorker;
  onmessage: ((event: { data: unknown }) => void) | null = null;
  onerror: ((error: unknown) => void) | null = null;
  constructor() {
    this.inner = new NodeWorker(WORKER_SCRIPT);
    this.inner.on("message", (data) => this.onmessage?.({ data }));
    this.inner.on("error", (error) => this.onerror?.(error));
  }
  postMessage(message: unknown, transfer?: Transferable[]) {
    this.inner.postMessage(message, transfer as never);
  }
  terminate() {
    void this.inner.terminate();
  }
}

function scaleFromOpeningPose(x: number, y: number, z: number): number {
  const { position: eye, target } = sampleSplinePose(0);
  const to = [x - eye[0], y + 8 - eye[1], z - eye[2]];
  const look = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
  const len = Math.hypot(...look);
  const fwd = look.map((v) => v / len);
  const depth = to[0] * fwd[0] + to[1] * fwd[1] + to[2] * fwd[2];
  if (depth <= 0) return 0;
  const right = [-fwd[2], 0, fwd[0]].map((v) => v / Math.hypot(fwd[0], fwd[2]));
  const up = [
    right[1] * fwd[2] - right[2] * fwd[1],
    right[2] * fwd[0] - right[0] * fwd[2],
    right[0] * fwd[1] - right[1] * fwd[0],
  ];
  const across = Math.abs(to[0] * right[0] + to[2] * right[2]) / depth;
  const above = Math.abs(to[0] * up[0] + to[1] * up[1] + to[2] * up[2]) / depth;
  const reach = Math.tan(HALF_FOV) * 1.1;
  return across > reach * ASPECT || above > reach ? 0 : 540 / Math.tan(HALF_FOV) / depth;
}

test("living forest 12-species 256-tree growth and +5 yr clearing benchmark", async () => {
  await loadModule();
  vi.stubGlobal("Worker", ThreadWorker);

  const specs = JSON.parse(WebForestRenderer.landscapeSpecsJson(COUNT)) as LandscapeTreeSpec[];
  const neighbors = JSON.parse(WebForestRenderer.landscapeNeighborsJson(COUNT, 25, 8)) as number[][];
  const trees: GrowingTree[] = specs.map((s, i) => {
    const row = palette[s.stand];
    const family = presetById(row[i % row.length]);
    family.skeleton.seed = s.seed;
    family.age = 1_000_000;
    applySlopeRootRetraction(family, s);
    return { family: wire(family), placement: [s.x, s.y, s.z, s.yaw], horizon: 1_000_000 };
  });

  const scales: number[] = [];
  const positions: [number, number][] = [];
  const updatedIds = new Set<number>();
  let bytes = 0;
  let packs = 0;
  const renderer = {
    needsHeroRefresh: () => false,
    viewScales: () => Float32Array.from(scales),
    addPackedTree: (packed: Uint8Array, _f: string, x: number, y: number, z: number) => {
      bytes += packed.length;
      packs++;
      positions.push([x, z]);
      return scales.push(scaleFromOpeningPose(x, y, z)) - 1;
    },
    updatePackedTree: (id: number, packed: Uint8Array) => {
      bytes += packed.length;
      packs++;
      updatedIds.add(id);
    },
  } as unknown as WebForestRenderer;

  const pool = new LandscapeWorkerPool(WORKERS);
  const metrics = growthMetrics();
  const growth = new ForestGrowth(pool, trees, neighbors, metrics, new Map(), COARSE);
  growth.attach(renderer);

  const tick = (ms = FRAME_MS) =>
    new Promise((r) => setTimeout(r, ms)).then(() => {
      metrics.growthStepsPresented = metrics.growthStepsApplied;
      growth.frame();
    });

  try {
    const t0 = performance.now();
    growth.growTo(GOAL_YEAR, "play");
    while (metrics.growthStepsPresented < COUNT * GOAL_YEAR) await tick();
    const maturity256Sec = +((performance.now() - t0) / 1000).toFixed(2);
    const firstSproutMs = Math.round(metrics.firstTreeMs);

    // Fell tree 0 and step +5 yr, waiting until every disturbed clearing neighbor reaches Year 30.
    const felled = specs[0];
    const felledTreeId = growth.fellTree(0);
    const clearingTreeIds = positions
      .map(([x, z], id) => ({ x, z, id }))
      .filter(({ x, z, id }) => id !== felledTreeId && Math.hypot(x - felled.x, z - felled.z) <= 25)
      .map(({ id }) => id);
    expect(clearingTreeIds.length).toBeGreaterThan(0);
    updatedIds.clear();
    const tClearing = performance.now();
    growth.growTo(GOAL_YEAR + 5, "jump");
    while (!clearingTreeIds.every((id) => updatedIds.has(id))) await tick(4);
    await tick(FRAME_MS);
    const clearingStep5YrSec = +((performance.now() - tClearing) / 1000).toFixed(2);
    // Wait until EVERY standing tree (all COUNT - 1 unfelled trees) has applied its Year 30 pack.
    while (updatedIds.size < COUNT - 1) await tick(4);
    await tick(FRAME_MS);
    const forestStep5YrSec = +((performance.now() - tClearing) / 1000).toFixed(2);

    const out = process.env.WORLD_GROWTH_OUT ?? ".flow/evidence/living-forest-cinema/raw/worker-growth.json";
    mkdirSync(out.slice(0, out.lastIndexOf("/")), { recursive: true });
    const result = {
      firstSproutMs,
      maturity256Sec,
      clearingStep5YrSec,
      forestStep5YrSec,
      treesBesideTheFelling: clearingTreeIds.length,
      workers: WORKERS,
      speciesCount: 12,
      goalYear: GOAL_YEAR,
      packs,
      transferredMb: +(bytes / 2 ** 20).toFixed(1),
      growthSource: {
        benchmark: "scripts/world-growth-bench.ts (Node worker_threads, 12 Wasm workers, 12-species apps/world/palette.json, 256 trees, counting renderer)",
        scope: "Measured live on this commit in Node; excludes GPU presentation (measured separately on native RTX 3080 Vulkan).",
      },
    };
    writeFileSync(out, JSON.stringify(result, null, 2) + "\n");
    expect(firstSproutMs).toBeLessThanOrEqual(1000);
    expect(maturity256Sec).toBeLessThanOrEqual(20);
    expect(clearingStep5YrSec).toBeLessThanOrEqual(1.5);
  } finally {
    pool.dispose();
  }
});

/* The valley's growth in a real browser, without WebGPU: the page's own pool
 * (`landscape-worker.ts` in Web Workers), scheduler and `growValley`, placing
 * into a forest that only counts bytes. It proves the worker half in the
 * browser and times it; the arenas, the upload and the drawn frame are not
 * in it, so `frameP95Ms` here is the render thread's own stalls, not the
 * presented p95 of the acceptance. Serve with the site config and open
 * /.flow/evidence/fast-live-forest-growth/bench/browser/index.html?view=camera
 * (`view`: `camera` sees each tree from the page's opening pose; a number is
 * the pixels a metre every tree is seen at, 20 the foreground, 0 the far ridge). */
import { loadModule } from "@telperion/render/module";
import { WebForestRenderer } from "@telperion/render/bindings";
import { presetById } from "telperion/presets";
import { wire } from "telperion/internal/wire";
import {
  ForestGrowth, growValley, growthMetrics, packInterval, type GrowingTree,
} from "../../../../../apps/landscape/landscape-growth";
import { LandscapeWorkerPool } from "../../../../../apps/landscape/landscape-pool";
import {
  applySlopeRootRetraction, sampleSplinePose, STAND_PRESET, type LandscapeTreeSpec,
} from "../../../../../apps/landscape/landscape-tour";

const COUNT = 256;
const query = new URLSearchParams(location.search);
const view = query.get("view") ?? "camera";
/** The renderer's field of view and the 16:9 canvas the page opens with. */
const HALF_FOV = (38 / 2) * (Math.PI / 180);
const ASPECT = 16 / 9;

/** What `ForestRenderer::view_scales` answers for a tree standing at
 * `(x, y, z)`, from the page's opening pose: the 1080p pixels a metre of it
 * spans, 0 outside the frustum (taken a tenth wider, for the crown). */
function scaleFromOpeningPose(x: number, y: number, z: number): number {
  const { position: eye, target } = sampleSplinePose(0);
  const to = [x - eye[0], y + 8 - eye[1], z - eye[2]];
  const look = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
  const length = Math.hypot(...look);
  const forward = look.map((v) => v / length);
  const depth = to[0] * forward[0] + to[1] * forward[1] + to[2] * forward[2];
  if (depth <= 0) return 0;
  const right = [-forward[2], 0, forward[0]].map((v) => v / Math.hypot(forward[0], forward[2]));
  const up = [
    right[1] * forward[2] - right[2] * forward[1],
    right[2] * forward[0] - right[0] * forward[2],
    right[0] * forward[1] - right[1] * forward[0],
  ];
  const across = Math.abs(to[0] * right[0] + to[2] * right[2]) / depth;
  const above = Math.abs(to[0] * up[0] + to[1] * up[1] + to[2] * up[2]) / depth;
  const reach = Math.tan(HALF_FOV) * 1.1;
  return across > reach * ASPECT || above > reach ? 0 : 540 / Math.tan(HALF_FOV) / depth;
}

const scaleAt = (x: number, y: number, z: number) =>
  view === "camera" ? scaleFromOpeningPose(x, y, z) : Number(view);
/** `heroes=n`: the n trees largest in the view hold a Hero slot throughout,
 * so every year they show is refined to its full mesh as well. */
const HEROES = Number(query.get("heroes") ?? 0);

function countingForest() {
  const stats = { bytes: 0, packs: 0 };
  const take = (packed: Uint8Array) => {
    stats.bytes += packed.length;
    stats.packs++;
  };
  const scales: number[] = [];
  const positions: [number, number][] = [];
  const updatedIds = new Set<number>();
  const heroes = { bytes: 0, meshes: 0 };
  const resident = (id: number) =>
    HEROES > 0 && scales.filter((scale) => scale > scales[id]).length < HEROES;
  const renderer = {
    clear() {}, loadLandscapeTerrain() {}, clearUndergrowth() {}, setCinemaGrade() {},
    setLandscapeFloorBytes() {}, compactGrowthArenas() {}, growthCompactions: () => 1,
    needsHeroRefresh: resident,
    viewScales: () => Float32Array.from(scales),
    addPackedTree: (packed: Uint8Array, _family: string, x: number, y: number, z: number) => {
      take(packed);
      positions.push([x, z]);
      return scales.push(scaleAt(x, y, z)) - 1;
    },
    updatePackedTree: (id: number, packed: Uint8Array, hero?: Uint8Array) => {
      take(packed);
      updatedIds.add(id);
      if (hero) {
        heroes.bytes += hero.length;
        heroes.meshes++;
      }
    },
  } as unknown as WebForestRenderer;
  return { renderer, stats, scales, heroes, positions, updatedIds };
}

const p95 = (values: number[]) =>
  +[...values].sort((a, b) => a - b)[Math.floor(values.length * 0.95)]?.toFixed(1);

async function grown(pool: LandscapeWorkerPool) {
  const metrics = growthMetrics();
  const { renderer, stats, scales, heroes } = countingForest();
  // The page's draw loop: it presents what the frame before applied.
  const frames: number[] = [];
  let last = performance.now();
  let drawing = true;
  const draw = (now: number) => {
    frames.push(now - last);
    last = now;
    metrics.growthStepsPresented = metrics.growthStepsApplied;
    if (drawing) requestAnimationFrame(draw);
  };
  requestAnimationFrame(draw);
  await growValley(Promise.resolve(renderer), pool, COUNT, () => true, () => {}, new Map(), metrics, true);
  drawing = false;
  return {
    growthS: +(metrics.growthMs / 1000).toFixed(2), firstTreeMs: Math.round(metrics.firstTreeMs),
    simulated: metrics.growthStepsSimulated, packs: metrics.packsApplied,
    applyMs: Math.round(metrics.packMs), transferredMb: +(stats.bytes / 2 ** 20).toFixed(1),
    frames: frames.length, frameP95Ms: p95(frames), frameMaxMs: +Math.max(...frames).toFixed(1),
    // Trees by the cadence their place in the view gives them: every year, 2, 3, 4.
    treesByInterval: [1, 2, 3, 4].map((every) => scales.filter((s) => packInterval(s) === every).length),
    heroMeshes: heroes.meshes, heroMb: +(heroes.bytes / 2 ** 20).toFixed(1),
  };
}

async function fiveYearsAfterAFelling(pool: LandscapeWorkerPool) {
  const specs = JSON.parse(WebForestRenderer.landscapeSpecsJson(COUNT)) as LandscapeTreeSpec[];
  const neighbors = JSON.parse(WebForestRenderer.landscapeNeighborsJson(COUNT, 25, 8)) as number[][];
  const lastYear = Math.max(...specs.map((spec) => spec.age));
  const trees = specs.map<GrowingTree>((spec) => {
    const family = presetById(STAND_PRESET[spec.stand].presetId);
    family.skeleton.seed = spec.seed;
    family.age = spec.age + 5;
    applySlopeRootRetraction(family, spec);
    return {
      family: wire(family), placement: [spec.x, spec.y, spec.z, spec.yaw],
      horizon: spec.age + 5, planted: lastYear - spec.age,
    };
  });
  pool.clear();
  const metrics = growthMetrics();
  const { renderer, stats, positions, updatedIds } = countingForest();
  const growth = new ForestGrowth(pool, trees, neighbors, metrics, new Map());
  growth.attach(renderer);
  const frame = () => new Promise(requestAnimationFrame).then(() => {
    metrics.growthStepsPresented = metrics.growthStepsApplied;
    growth.frame();
  });
  const mature = specs.reduce((sum, spec) => sum + spec.age, 0);
  growth.growTo(lastYear, "jump");
  while (metrics.growthStepsPresented < mature) await frame();
  const before = stats.packs;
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
  while (!clearingTreeIds.every((id) => updatedIds.has(id))) await frame();
  await frame();
  const clearingS = seconds();
  while (metrics.growthStepsPresented < mature + 5 * COUNT) await frame();
  return { treesBesideTheFelling: clearingTreeIds.length, clearingS, forestS: seconds(), packs: stats.packs - before };
}

async function run() {
  await loadModule();
  const pool = new LandscapeWorkerPool();
  const result = {
    browser: navigator.userAgent, threads: navigator.hardwareConcurrency, workers: pool.size,
    visible: document.visibilityState, view,
    valley: await grown(pool),
    fiveYearsAfterAFelling: query.has("valleyOnly") ? null : await fiveYearsAfterAFelling(pool),
  };
  pool.dispose();
  return result;
}

const out = document.getElementById("out")!;
run().then(
  (result) => {
    out.textContent = JSON.stringify(result, null, 1);
    document.title = "done";
    (window as unknown as { __growthBench: unknown }).__growthBench = result;
  },
  (error: unknown) => {
    out.textContent = `failed: ${error instanceof Error ? error.stack : String(error)}`;
    document.title = "failed";
  },
);

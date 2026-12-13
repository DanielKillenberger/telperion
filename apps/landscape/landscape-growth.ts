import { presetById } from "telperion/presets";
import { wire } from "telperion/internal/wire";
import { WebForestRenderer } from "@telperion/render/bindings";
import type { LandscapeDensity, LandscapeProgress } from "./landscape-hud";
import { HERO_SPACING_MS, type GrowthMesh, type LandscapeWorkerPool, type PlacedTrees, type Placement } from "./landscape-pool";
import { applySlopeRootRetraction, STAND_PRESET, type LandscapeTreeSpec } from "./landscape-tour";

export function growthMetrics() {
  return {
    growthStepsApplied: 0, growthStepsPresented: 0, treesSprouted: 0, treesMature: 0, meanTreeAge: 0,
    lastHeroMs: 0, heroCostMs: 0, heroRefreshes: 0,
    maxTreeAge: 0, firstTreeMs: 0, compactions: 0, growthMs: 0, packMs: 0,
  };
}

/** Each worker owns its sessions. A year's last jobs can still be running
 * when the next pass starts, but a tree always draws before its next turn. */
export async function growValley(
  rendererReady: Promise<WebForestRenderer>,
  pool: LandscapeWorkerPool,
  count: LandscapeDensity,
  isCurrent: () => boolean,
  onProgress: (progress: LandscapeProgress | null) => void,
  specIds: PlacedTrees,
  metrics: ReturnType<typeof growthMetrics>,
  initialLoad: boolean,
): Promise<boolean> {
  const started = performance.now();
  for (const mark of performance.getEntriesByType("mark")) {
    if (mark.name.startsWith("valley-")) performance.clearMarks(mark.name);
  }
  onProgress({ current: 0, total: count, label: "Planting the valley…" });
  specIds.clear();
  pool.clear();
  const floor = pool.growFloor(count);
  const specs = JSON.parse(WebForestRenderer.landscapeSpecsJson(count)) as LandscapeTreeSpec[];
  const neighbors = JSON.parse(WebForestRenderer.landscapeNeighborsJson(count, 25, 8)) as number[][];
  const placements = specs.map<Placement>(({ x, y, z, yaw }) => [x, y, z, yaw]);
  const families = specs.map((spec) => {
    const family = presetById(STAND_PRESET[spec.stand].presetId);
    family.skeleton.seed = spec.seed;
    family.age = spec.age;
    applySlopeRootRetraction(family, spec);
    return wire(family);
  });
  const lastYear = Math.max(...specs.map((tree) => tree.age));
  const total = specs.reduce((sum, tree) => sum + tree.age, 0);
  const ages = new Uint32Array(count);
  // A skipped WebGPU draw leaves the packed year live. Only that tree must
  // wait for presentation before dispatching its next year.
  const lastPackedStep = new Uint32Array(count);
  const rendererIds: (number | undefined)[] = [];
  const crowns: GrowthMesh["crown"][] = [];
  const ready: { id: number; age: number; mesh: GrowthMesh; hero?: Uint8Array }[] = [];
  const running = new Uint8Array(pool.size);
  let year = 1;
  let pending = specs.map((_, id) => id);
  let error: unknown;
  const fail = (reason: unknown) => { error = reason; };

  // Dispatch in placement order, skipping busy owners. Read the newest
  // crown available at dispatch, never a snapshot from a previous pass.
  function dispatch() {
    while (isCurrent() && !error && ready.length < pool.size * 2) {
      if (!pending.length) {
        if (year === lastYear) return;
        year++;
        pending = specs.flatMap((tree, id) => tree.age >= year ? [id] : []);
      }
      const at = pending.findIndex(id =>
        running[id % pool.size] < 2 && ages[id] === year - 1 &&
        lastPackedStep[id] <= metrics.growthStepsPresented,
      );
      if (at < 0) return;
      const [id] = pending.splice(at, 1);
      const age = ages[id] + 1;
      const nearby = neighbors[id].filter(j => crowns[j]);
      running[id % pool.size]++;
      void pool.advanceTreeCoarse(
        id, families[id], age, age <= 12 ? 1 : 0.3, age <= 12 ? 0 : 0.014,
        nearby.length ? [placements[id], nearby.map(j => [placements[j], crowns[j]])] : undefined,
      ).then(mesh => {
        if (!isCurrent()) return;
        running[id % pool.size]--;
        crowns[id] = mesh.crown;
        ready.push({ id, age, mesh });
        dispatch();
      }).catch(fail);
    }
  }

  dispatch();
  const floorReady = Promise.all([rendererReady, floor]).then(([renderer, bytes]) => {
    if (isCurrent()) renderer.setLandscapeFloorBytes(bytes);
  }).catch(fail);
  const renderer = await rendererReady;
  if (!isCurrent()) return false;
  if (!initialLoad) renderer.clear();
  renderer.loadLandscapeTerrain(count);
  renderer.clearUndergrowth();
  renderer.setCinemaGrade(true);
  let lastHud = started;
  while (metrics.growthStepsPresented < total) {
    await new Promise(requestAnimationFrame);
    if (!isCurrent()) return false;
    if (error) throw error;
    const begin = performance.now();
    // A deferred resident must not block other trees or spin in this frame.
    let remaining = ready.length;
    while (remaining-- > 0 && performance.now() - begin < 2) {
      const { id, age, mesh, hero } = ready.shift()!;
      const treeId = rendererIds[id];
      const args = [mesh.bytes, families[id], ...placements[id]] as const;
      if (treeId === undefined) {
        const { index } = JSON.parse(renderer.addTreeMeshBytes(...args, age < specs[id].age)) as { index: number };
        rendererIds[id] = index;
        if (++metrics.treesSprouted === 1) {
          metrics.firstTreeMs = performance.now() - started;
          performance.mark("valley-first-tree");
        }
      } else {
        // Keep the previous year visible until both meshes can be replaced
        // together. No next advance is eligible until this year is presented.
        const refresh = renderer.needsHeroRefresh(treeId);
        if (refresh && age > 12 && !hero) {
          void pool.refineHero(id).then(detail => {
            if (!isCurrent()) return;
            if (detail.age !== age) throw new Error("Hero and growth years diverged");
            ready.push({ id, age, mesh, hero: detail.bytes });
          }).catch(fail);
          continue;
        }
        const now = performance.now();
        if (refresh && now - metrics.lastHeroMs < HERO_SPACING_MS) {
          ready.push({ id, age, mesh, hero });
          continue;
        }
        const fullWood = age <= 12 && age < specs[id].age;
        const replacement = refresh && !fullWood ? hero ?? mesh.bytes : undefined;
        renderer.updateTreeMeshBytes(treeId, ...args, fullWood, replacement);
        if (refresh) {
          metrics.lastHeroMs = now;
          metrics.heroCostMs = performance.now() - now;
          metrics.heroRefreshes++;
        }
      }
      ages[id] = age;
      specIds.set(rendererIds[id]!, { id, age });
      if (age === specs[id].age) metrics.treesMature++;
      lastPackedStep[id] = ++metrics.growthStepsApplied;
      metrics.meanTreeAge = metrics.growthStepsApplied / count;
      if (age > metrics.maxTreeAge) {
        metrics.maxTreeAge = age;
        if (age % 10 === 0) performance.mark(`valley-year-${age}`);
      }
    }
    metrics.packMs += performance.now() - begin;
    metrics.compactions = renderer.growthCompactions();
    dispatch();
    if (begin - lastHud >= 100 || metrics.growthStepsPresented === total) {
      lastHud = begin;
      onProgress({
        current: metrics.growthStepsApplied, total, annual: true,
        label: `Growing competing forest · Year ${metrics.maxTreeAge} / ${lastYear}`,
      });
    }
  }
  await floorReady;
  if (!isCurrent()) return false;
  if (error) throw error;
  renderer.compactGrowthArenas();
  metrics.compactions = renderer.growthCompactions();
  metrics.growthMs = performance.now() - started;
  performance.mark("valley-mature");
  return true;
}

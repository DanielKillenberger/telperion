import { expect, test, vi } from "vitest";
import { WebForestRenderer } from "@telperion/render/bindings";
import { loadModule } from "@telperion/render/module";
import { creekPose, growCreek } from "./creek";
import { growthMetrics } from "./landscape-growth";
import type { LandscapeWorkerPool } from "./landscape-pool";
import type { LandscapeTreeSpec } from "./landscape-tour";

test("the two openings stand on the same ground and look down the creek", async () => {
  await loadModule();
  const wide = creekPose(false), narrow = creekPose(true);
  expect(narrow.position).toEqual(wide.position);
  const [x, y, z] = wide.position;
  expect(y - WebForestRenderer.creekHeight(x, z)).toBeCloseTo(1.6);
  expect(narrow.target[0]).toBeLessThan(wide.target[0]);
  expect(wide.target[2]).toBeLessThan(z);
});

test("each creek tree grows every year before its single final pack", async () => {
  await loadModule();
  const { trees } = JSON.parse(WebForestRenderer.creekPlanting()) as { trees: LandscapeTreeSpec[] };
  const ages = new Map<number, number>();
  const seeds = new Set<number>();
  const pool = {
    assign() {}, rest() {},
    async stepTree(id: number, family: string, age: number, neighborhood: unknown) {
      if (age === 1) seeds.add(JSON.parse(family).skeleton.seed);
      if (age === 2 && id === 0) expect(neighborhood).toBeDefined();
      ages.set(id, age);
      return { crown: {} };
    },
    async packYear(id: number) {
      expect(ages.get(id)).toBe(trees[id].age);
      return { age: ages.get(id), packed: new Uint8Array() };
    },
  };
  const floorSeeds = new Set<number>();
  let index = 0;
  const renderer = {
    viewScales: () => [], needsHeroRefresh: () => false,
    reserveMaterials() {}, loadCreekGround() {}, setCinemaGrade() {}, compactGrowthArenas() {},
    addTree(family: string) { floorSeeds.add(JSON.parse(family).skeleton.seed); },
    addPackedTree() { return index++; },
  };
  const metrics = growthMetrics();
  vi.stubGlobal("requestAnimationFrame", (next: () => void) => setTimeout(next, 0));
  try {
    const loaded = await growCreek(Promise.resolve(renderer as unknown as WebForestRenderer),
      pool as unknown as LandscapeWorkerPool, () => true, new Map(), metrics, () => {});
    expect(loaded).toBe(true);
    expect(seeds.size).toBe(153);
    expect(floorSeeds.size).toBe(34);
    expect(metrics.packsApplied).toBe(seeds.size);
    expect(metrics.growthStepsSimulated).toBe(trees.reduce((sum,t) => sum + t.age, 0));
  } finally {
    vi.unstubAllGlobals();
  }
});

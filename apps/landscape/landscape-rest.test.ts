import { afterEach, expect, it, vi } from "vitest";
import { presetById } from "telperion/presets";
import { wire } from "telperion/internal/wire";
import { LandscapeWorkerPool, type Neighborhood } from "./landscape-pool";
import type { CrownSummary, WorkerRequest, WorkerResponse } from "./landscape-worker";

/** The page's own worker script, run on this thread. */
class InlineWorker {
  onmessage!: (event: { data: WorkerResponse }) => void;
  static script: (event: { data: WorkerRequest }) => void;
  postMessage(data: WorkerRequest) {
    vi.stubGlobal("postMessage", (reply: WorkerResponse) => this.onmessage({ data: reply }));
    InlineWorker.script({ data });
  }
  terminate() {}
}

afterEach(() => vi.unstubAllGlobals());

it("a tree let go and grown again is the tree that was kept, its mesh and ten years on", async () => {
  await import("./landscape-worker");
  InlineWorker.script = (globalThis as unknown as { onmessage: typeof InlineWorker.script }).onmessage;
  vi.stubGlobal("Worker", InlineWorker);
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
    const grow = async (rests: boolean) => {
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
    expect(kept).toHaveLength(6);
    kept.forEach((bytes, i) => expect(Buffer.from(bytes).equals(again[i]), `${preset}, part ${i}`).toBe(true));
  }
}, 60_000);

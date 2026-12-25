import { afterEach, expect, it, vi } from "vitest";
import { discardMismatchedHeroes, LandscapeWorkerPool, nextHeroIndex } from "./landscape-pool";
import type { WorkerRequest, WorkerResponse } from "./landscape-worker";

const crown = { center: [0, 1, 0], radius: 1, half_height: 1, leaf_area: 2, extinction_k: 0.5 } as const;
const workers: TestWorker[] = [];
class TestWorker {
  messages: WorkerRequest[] = [];
  onmessage!: (event: { data: WorkerResponse }) => void;
  constructor() { workers.push(this); }
  postMessage(message: WorkerRequest) { this.messages.push(message); }
  finish(index: number) {
    const job = this.messages[index];
    if (job.type === "clear") throw new Error("no reply for clear");
    const { jobId } = job;
    this.onmessage({
      data: job.type === "step"
        ? { type: "grown", jobId, crown, age: job.targetAge }
        : job.type === "pack" ? { type: "packed", jobId, age: 1, packed: new ArrayBuffer(2) }
        : { type: "mesh", jobId, buffer: new ArrayBuffer(1), age: 8 },
    });
  }
}

afterEach(() => {
  vi.unstubAllGlobals();
  workers.length = 0;
});

it("sends mature refinements before queued growth on the owning worker, in order", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(2);
  const jobs = [
    pool.growPacked(0, "{}"), pool.growPacked(2, "{}"),
    pool.refineHero(4), pool.refineHero(6), pool.growPacked(1, "{}"),
  ];
  const [first, second] = workers;
  second.finish(0);
  first.finish(0);
  expect(first.messages[1]).toMatchObject({ type: "refine", specId: 4 });
  first.finish(1);
  expect(first.messages[2]).toMatchObject({ type: "refine", specId: 6 });
  first.finish(2);
  expect(first.messages[3]).toMatchObject({ type: "grow", specId: 2 });
  first.finish(3);
  await Promise.all(jobs);
});

it("packs a year before its tree's next, sending a family once and a Hero past other trees' years", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1);
  const pack = { fullWood: true, passing: true, hero: false };
  const first = pool.stepTree(3, "{birch}", 1);
  const packed = pool.packYear(3, pack);
  const second = pool.stepTree(3, "{birch}", 2, [[0, 0, 0, 0], [[[1, 0, 0, 0], crown]]]);
  const other = pool.stepTree(5, "{oak}", 2);
  const hero = pool.refineNow(3);
  const [worker] = workers;
  for (let i = 0; i < 5; i++) worker.finish(i);
  expect(await first).toEqual({ age: 1, crown });
  expect(await packed).toEqual({ age: 1, packed: new Uint8Array(2), hero: undefined });
  await Promise.all([second, other, hero]);
  // The Hero waits for its own tree's year, never for another tree's.
  expect(worker.messages.map(m => m.type === "clear" ? m.type : [m.type, m.specId])).toEqual(
    [["step", 3], ["pack", 3], ["step", 3], ["refine", 3], ["step", 5]],
  );
  expect(worker.messages.map(m => m.type === "step" && m.familyJson)).toEqual(
    ["{birch}", false, "", false, "{oak}"],
  );
  expect(worker.messages[2]).toMatchObject({
    neighborJson: JSON.stringify([[0, 0, 0, 0], [[[1, 0, 0, 0], crown]]]),
  });
  expect(worker.messages[1]).toMatchObject({ pack });
  // A reset drops the sessions, so the family travels again.
  pool.clear();
  void pool.stepTree(3, "{birch}", 1);
  expect(worker.messages.at(-1)).toMatchObject({ type: "step", familyJson: "{birch}" });
});

it("deals the longest-lived trees evenly, and keeps each tree on its worker", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(3);
  // Heaviest first: 9, 8 and 7 lead the three workers, then the deal turns back.
  pool.assign([9, 8, 7, 6, 5, 4, 3]);
  const jobs = [9, 8, 7, 6, 5, 4, 3, 10].map(id => pool.stepTree(id, "{}", 1));
  jobs.push(pool.stepTree(6, "{}", 2), pool.refineNow(6).then(() => ({}) as never));
  for (let i = 0; i < 4; i++) for (const worker of workers) if (worker.messages[i]) worker.finish(i);
  await Promise.all(jobs);
  const held = workers.map(worker => worker.messages.map(m => m.type !== "clear" && [m.type, m.specId]));
  expect(held).toEqual([
    [["step", 9], ["step", 4], ["step", 3]],
    [["step", 8], ["step", 5], ["step", 10]],
    [["step", 7], ["step", 6], ["step", 6], ["refine", 6]],
  ]);
});

it("lets a growing forest answer for the Hero of a tree it has not settled", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1);
  const grown = { bytes: Uint8Array.of(7), age: 7 };
  pool.heroSource = id => id === 2 ? Promise.resolve(grown) : undefined;
  expect(await pool.refineHero(2)).toBe(grown);
  const settled = pool.refineHero(4);
  const [worker] = workers;
  expect(worker.messages).toMatchObject([{ type: "refine", specId: 4 }]);
  worker.finish(0);
  expect((await settled).age).toBe(8);
  pool.clear();
  expect(pool.heroSource).toBeNull();
});

it("discards queued work at reset and ignores the old in-flight result", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1);
  const old = [pool.growFloor(64), pool.refineHero(1)];
  pool.clear();
  for (const job of old) await expect(job).rejects.toThrow("Valley reset");
  const fresh = pool.growPacked(1, "{}");
  const [worker] = workers;
  worker.finish(0);
  expect(worker.messages.map(m => m.type)).toEqual(["floor", "clear", "grow"]);
  worker.finish(2);
  await fresh;
});

it("keeps a stranded prewarm from blocking nearer ready trees", () => {
  const ready = [{ treeId: 4 }, { treeId: 7 }, { treeId: 3 }];
  const view = { hasPendingHeroes: () => true, wantedHeroes: () => Uint32Array.of(3, 7) };
  expect(nextHeroIndex(ready, view, 44)).toBe(-1);
  expect(nextHeroIndex(ready, view, 45)).toBe(-1);
  expect(nextHeroIndex(ready, { ...view, wantedHeroes: () => new Uint32Array() }, 800)).toBe(0);
  expect(nextHeroIndex(ready, view, 800)).toBe(2);
  expect(nextHeroIndex(ready, { ...view, hasPendingHeroes: () => false }, 45)).toBe(2);
});

it("paces expensive uploads during motion without delaying cheap or stationary ones", () => {
  const view = { hasPendingHeroes: () => false, wantedHeroes: () => Uint32Array.of(7) };
  const ready = [{ treeId: 7 }];
  expect(nextHeroIndex(ready, view, 45, 4)).toBe(0);
  expect(nextHeroIndex(ready, view, 45, 30)).toBe(-1);
  expect(nextHeroIndex(ready, view, 300, 30)).toBe(0);
  expect(nextHeroIndex(ready, view, 800, 150)).toBe(0);
  expect(nextHeroIndex(ready, view, 45)).toBe(0);
});

it("drops late and ahead-of-display Hero results before upload", () => {
  const placed = new Map([[4, { id: 0, age: 8 }], [6, { id: 1, age: 7 }]]);
  const ready = [{ treeId: 4, age: 8 }, { treeId: 6, age: 8 }];
  discardMismatchedHeroes(ready, placed);
  expect(ready).toEqual([{ treeId: 4, age: 8 }]);
  placed.set(4, { id: 0, age: 9 });
  discardMismatchedHeroes(ready, placed);
  expect(ready).toEqual([]);
});

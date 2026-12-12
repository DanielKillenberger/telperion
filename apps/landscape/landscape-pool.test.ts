import { afterEach, expect, it, vi } from "vitest";
import { discardMismatchedHeroes, LandscapeWorkerPool, nextHeroIndex } from "./landscape-pool";
import type { WorkerRequest, WorkerResponse } from "./landscape-worker";

const workers: TestWorker[] = [];
class TestWorker {
  messages: WorkerRequest[] = [];
  onmessage!: (event: { data: WorkerResponse }) => void;
  constructor() { workers.push(this); }
  postMessage(message: WorkerRequest) { this.messages.push(message); }
  finish(index: number) {
    const job = this.messages[index];
    if (job.type === "clear") throw new Error("no reply for clear");
    this.onmessage({ data: { type: "mesh", jobId: job.jobId, buffer: new ArrayBuffer(1), crown: null, age: 8 } });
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
    pool.growCoarse(0, "{}", 1, 0), pool.growCoarse(2, "{}", 1, 0),
    pool.refineHero(4), pool.refineHero(6), pool.growCoarse(1, "{}", 1, 0),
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

it("discards queued work at reset and ignores the old in-flight result", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1);
  const old = [pool.growFloor(64), pool.refineHero(1)];
  pool.clear();
  for (const job of old) await expect(job).rejects.toThrow("Valley reset");
  const fresh = pool.growCoarse(1, "{}", 1, 0);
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

import { afterEach, expect, it, vi } from "vitest";
import { discardMismatchedHeroes, LandscapeWorkerPool, type Neighborhood } from "./landscape-pool";
import type { WorkerRequest, WorkerResponse } from "./landscape-worker";

const crown = { center: [0, 1, 0], radius: 1, half_height: 1, leaf_area: 2, extinction_k: 0.5 } as const;
const workers: TestWorker[] = [];
class TestWorker {
  messages: WorkerRequest[] = [];
  onmessage!: (event: { data: WorkerResponse }) => void;
  constructor() { workers.push(this); }
  postMessage(message: WorkerRequest) { this.messages.push(message); }
  ended = false;
  /** Bytes of each mesh it answers with. */
  static mesh = 1;
  terminate() { this.ended = true; }
  finish(index: number) {
    const job = this.messages[index];
    if (job.type === "clear") throw new Error("no reply for clear");
    const { jobId } = job;
    this.onmessage({
      data: job.type === "step"
        ? { type: "grown", jobId, crown, age: job.targetAge }
        : job.type === "pack" ? { type: "packed", jobId, age: 1, packed: new ArrayBuffer(2) }
        : job.type === "release" ? { type: "released", jobId }
        : { type: "mesh", jobId, buffer: new ArrayBuffer(TestWorker.mesh), age: 8 },
    });
  }
}

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  workers.length = 0;
  TestWorker.mesh = 1;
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
  // A tree grown whole stands: its session goes before the next one grows.
  expect(first.messages[3]).toMatchObject({ type: "release", specId: 0 });
  first.finish(3);
  expect(first.messages[4]).toMatchObject({ type: "grow", specId: 2 });
  first.finish(4);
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

it("releases a tree after the work queued for it, and begins its id anew", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1);
  const last = pool.stepTree(3, "{birch}", 1);
  const gone = pool.release(3);
  const [worker] = workers;
  expect(worker.messages.map(m => m.type)).toEqual(["step"]);
  worker.finish(0);
  await last;
  worker.finish(1);
  await gone;
  void pool.stepTree(3, "{oak}", 1);
  expect(worker.messages[1]).toMatchObject({ type: "release", specId: 3 });
  // It held no other tree, so it ended.
  expect(workers[1].messages).toMatchObject([{ type: "step", specId: 3, familyJson: "{oak}" }]);
});

it("lets a standing tree go, ends the worker that holds none, and grows the tree again when asked", async () => {
  vi.useFakeTimers();
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1);
  const near: Neighborhood = [[0, 0, 0, 0], [[[1, 0, 0, 0], crown]]];
  const years = [{ targetAge: 1, neighborJson: undefined }, { targetAge: 2, neighborJson: JSON.stringify(near) }];
  void pool.stepTree(3, "{birch}", 1);
  void pool.stepTree(3, "{birch}", 2, near);
  void pool.stepTree(5, "{oak}", 1);
  pool.rest(3);
  pool.rest(3);
  const [first] = workers;
  [0, 1, 2, 3].forEach(i => first.finish(i));
  expect(first.messages.slice(3)).toMatchObject([{ type: "release", specId: 3 }]);
  // Tree 5 still grows, so its worker stays.
  vi.advanceTimersByTime(60_000);
  expect(first.ended).toBe(false);
  // It held a share of the forest: with none left it ends at once.
  pool.rest(5);
  first.finish(4);
  expect(first.ended).toBe(true);
  // A new worker grows a tree again for its mesh, and waits a while for more.
  const hero = pool.refineHero(3);
  const second = workers[1];
  expect(second.messages).toEqual([{ type: "refine", jobId: expect.any(Number), specId: 3, again: { familyJson: "{birch}", years } }]);
  second.finish(0);
  await hero;
  vi.advanceTimersByTime(900);
  void pool.refineHero(5);
  vi.advanceTimersByTime(60_000);
  expect(second.ended).toBe(false);
  second.finish(1);
  vi.advanceTimersByTime(1000);
  expect(second.ended).toBe(true);
  // Another takes the tree on from its seed, then holds it.
  void pool.stepTree(3, "{birch}", 3);
  const third = workers[2];
  expect(third.messages).toMatchObject([{ type: "step", specId: 3, targetAge: 3, again: { familyJson: "{birch}", years } }]);
  third.finish(0);
  void pool.stepTree(3, "{birch}", 4);
  expect(third.messages[1]).toMatchObject({ type: "step", targetAge: 4, again: undefined });
  third.finish(1);
  vi.advanceTimersByTime(60_000);
  expect(third.ended).toBe(false);
  // A standing tree that leaves the forest needs no worker.
  await pool.release(5);
  expect(third.messages).toHaveLength(2);
});

it("shares the Heroes of standing trees among the freest workers", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(2);
  for (const id of [0, 2, 4]) void pool.growPacked(id, "{}");
  void pool.refineHero(0);
  void pool.refineHero(2);
  expect(workers[1].messages).toMatchObject([{ type: "refine", specId: 0 }]);
  workers[1].finish(0);
  expect(workers[1].messages[1]).toMatchObject({ type: "refine", specId: 2 });
});

it("grows as many standing trees again at once as their size leaves room for, and always one", async () => {
  vi.useFakeTimers();
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(4);
  const stand = async (id: number, mebibytes: number) => {
    TestWorker.mesh = mebibytes * 1024 * 1024;
    const mesh = pool.growPacked(id, "{}");
    const worker = workers.findLast(({ messages }) => messages.some(m => m.type === "grow" && m.specId === id))!;
    worker.finish(worker.messages.length - 1);
    await mesh;
    worker.finish(worker.messages.length - 1);
    vi.advanceTimersByTime(1000);
  };
  for (const id of [0, 1, 2]) await stand(id, 5);
  await stand(3, 20);
  await stand(4, 1);
  // Larger than all the room, it still goes when it goes alone.
  expect(pool.admits(3)).toBe(true);
  void pool.refineHero(0);
  expect(pool.admits(3)).toBe(false);
  expect(pool.admits(1)).toBe(true);
  void pool.refineHero(1);
  expect(pool.admits(2)).toBe(false);
  expect(pool.admits(4)).toBe(true);
  // A worker that is done keeps its memory, so the next tree goes there.
  workers.at(-1)!.finish(0);
  expect(pool.admits(2)).toBe(true);
  // A tree that still grows is refined where it lives.
  void pool.stepTree(9, "{}", 1);
  expect(pool.admits(9)).toBe(true);
});

it("holds back standing trees asked for together until they fit", async () => {
  vi.useFakeTimers();
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(4);
  TestWorker.mesh = 5 * 1024 * 1024;
  for (const id of [0, 1, 2, 3]) {
    const mesh = pool.growPacked(id, "{}");
    workers[id].finish(0);
    await mesh;
    workers[id].finish(1);
  }
  vi.advanceTimersByTime(1000);
  // A growing forest asks past the page (`ForestGrowth`), all in one frame.
  const asked = [0, 1, 2, 3].map(id => pool.refineNow(id));
  const refined = () => workers.slice(4).flatMap(({ messages }) => messages.map(m => m.type === "refine" && m.specId));
  expect(refined()).toEqual([0, 1]);
  // Those that wait go before the page's next.
  expect(pool.admits(0)).toBe(false);
  workers[4].finish(0);
  expect(refined().sort()).toEqual([0, 1, 2]);
  await expect(asked[0]).resolves.toMatchObject({ age: 8 });
  pool.clear();
  await expect(asked[3]).rejects.toThrow("Valley reset");
  await expect(asked[1]).rejects.toThrow("Valley reset");
  await expect(asked[2]).rejects.toThrow("Valley reset");
});

it("asks for a standing tree's mesh before the tree grows on or leaves", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1);
  for (const id of [0, 1, 2]) void pool.growPacked(id, "{}");
  for (let i = 0; i < 6; i++) workers[0].finish(i);
  for (const id of [0, 1, 2]) void pool.refineNow(id);
  const asked = () => workers[0].messages.slice(6).map(m => m.type !== "clear" && m.type !== "floor" && [m.type, m.specId]);
  expect(pool.admits(0)).toBe(false);
  void pool.stepTree(1, "", 9);
  void pool.release(2);
  for (let i = 6; i < 10; i++) workers[0].finish(i);
  expect(asked()).toEqual([["refine", 0], ["refine", 1], ["refine", 2], ["step", 1]]);
  expect(workers[0].messages[7]).toMatchObject({ again: { years: [{ targetAge: 0xffff_ffff }] } });
  expect(workers[0].messages[8]).toMatchObject({ again: { familyJson: "{}" } });
});

it("counts a worker among those growing trees again once the forest's last tree left it", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1);
  void pool.growPacked(0, "{}");
  workers[0].finish(0);
  workers[0].finish(1);
  void pool.stepTree(2, "{}", 1);
  void pool.refineNow(0);
  expect(pool.admits(0)).toBe(true);
  pool.rest(2);
  expect(pool.admits(0)).toBe(false);
});

it("lets a full mesh pass trees still waiting to be grown whole", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1);
  const first = pool.growPacked(0, "{}");
  void pool.growPacked(1, "{}");
  void pool.growPacked(2, "{}");
  workers[0].finish(0);
  await first;
  expect(pool.admits(0)).toBe(true);
  void pool.refineHero(0);
  workers[0].finish(1);
  expect(workers[0].messages[2]).toMatchObject({ type: "refine", specId: 0 });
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

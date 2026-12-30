import { afterEach, expect, it, vi } from "vitest";
import { discardMismatchedHeroes, heroRequestLimit, LandscapeWorkerPool, type Neighborhood } from "./landscape-pool";
import type { WorkerRequest, WorkerResponse } from "./landscape-worker";

const crown = { center: [0, 1, 0], radius: 1, half_height: 1, leaf_area: 2, extinction_k: 0.5 } as const;
const workers: TestWorker[] = [];

it("stages the next two standing meshes, including completed uploads still waiting", () => {
  const queue = [0, 1, 2, 3, 6];
  expect(queue.map(n => heroRequestLimit(false, 6, n))).toEqual([2, 1, 0, 0, 0]);
  expect(queue.map(n => heroRequestLimit(true, 6, n))).toEqual([6, 6, 6, 6, 0]);
});

class TestWorker {
  messages: WorkerRequest[] = [];
  onmessage!: (event: { data: WorkerResponse }) => void;
  onerror!: (event: ErrorEvent) => void;
  constructor() { workers.push(this); }
  postMessage(message: WorkerRequest) { if (message.type !== "module") this.messages.push(message); }
  ended = false;
  /** Bytes of each mesh it answers with. */
  static mesh = 1;
  /** What each pack leaves for the tree's full mesh. */
  static widths = new Float64Array([8, 0]);
  /** Bytes it says its memory has beyond its trees. */
  static spare = 0;
  terminate() { this.ended = true; }
  finish(index: number) {
    const job = this.messages[index];
    if (job.type === "clear" || job.type === "lend" || job.type === "module") throw new Error(`no reply for ${job.type}`);
    const { jobId } = job;
    this.onmessage({
      data: job.type === "step"
        ? { type: "grown", jobId, crown, age: job.targetAge, spare: TestWorker.spare }
        : job.type === "pack" ? { type: "packed", jobId, age: 1, packed: new ArrayBuffer(2), widths: job.pack.passing ? undefined : TestWorker.widths, spare: TestWorker.spare }
        : job.type === "release" ? { type: "released", jobId }
        : job.type === "start" ? { type: "started", jobId }
        : job.type === "take" ? { type: "taken", jobId }
        : { type: "mesh", jobId, buffer: new ArrayBuffer(TestWorker.mesh), age: 8, widths: job.type === "grow" ? TestWorker.widths : undefined },
    });
  }
}

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  workers.length = 0;
  TestWorker.mesh = 1;
  TestWorker.spare = 0;
});

it("asks for a full mesh with the widths its tree's last pack left, and none after a passing one", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1);
  const asked = () => workers.flatMap(({ messages }) => messages).filter(job => job.type === "refine").map(job => job.widths);
  const whole = pool.growPacked(1, "{}");
  workers[0].finish(0);
  await whole;
  void pool.refineHero(1);
  workers[0].finish(1);
  expect(asked()).toEqual([TestWorker.widths]);
  for (const passing of [false, true]) {
    void pool.stepTree(2, "{}", 1);
    const packed = pool.packYear(2, { fullWood: false, passing, hero: false });
    for (let i = workers[0].messages.length - 1; workers[0].messages[i]?.type !== "pack"; i++) workers[0].finish(i);
    workers[0].finish(workers[0].messages.length - 1);
    await packed;
    void pool.refineHero(2);
    workers[0].finish(workers[0].messages.length - 1);
  }
  expect(asked()).toEqual([TestWorker.widths, TestWorker.widths, undefined]);
  pool.dispose();
});

it("leaves a late pack's widths to the tree it was asked of, not to the next with its number", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1);
  const birch = pool.growPacked(7, "birch");
  await pool.release(7);
  const oak = pool.stepTree(7, "oak", 1), sent = workers[0].messages;
  workers[0].finish(0);
  await birch;
  while (sent.at(-1)?.type !== "step") {
    workers[0].finish(sent.length - 1);
    await new Promise(resolve => setTimeout(resolve));
  }
  workers[0].finish(sent.length - 1);
  await oak;
  const mesh = pool.refineHero(7), refine = sent.at(-1);
  workers[0].finish(sent.length - 1);
  await mesh;
  expect(refine).toMatchObject({ type: "refine", specId: 7, widths: undefined });
  pool.dispose();
});

/** A pool of one worker that holds trees 3 and 5 and has just grown past
 * them, a pack of tree 3 at work and tree 3's end waiting. */
async function swollen() {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(1), [old] = workers;
  const steps = [pool.stepTree(3, "{birch}", 1), pool.stepTree(5, "{oak}", 1)];
  const packed = pool.packYear(3, { fullWood: true, passing: true, hero: false });
  pool.rest(3);
  old.finish(0);
  expect(workers).toHaveLength(1);
  TestWorker.spare = 801 * 1024 * 1024;
  old.finish(1);
  await Promise.all(steps);
  return { pool, old, next: workers[1], packed };
}
const fail = (worker: TestWorker, index: number, specId?: number) => {
  const { jobId } = worker.messages[index] as { jobId: number };
  worker.onmessage({ data: { type: "error", jobId, message: "no room", specId } });
};
const types = (worker: TestWorker) => worker.messages.map(m => m.type);

it("moves a worker's trees to a new one once its memory is far larger than they are", async () => {
  const { old, next, packed } = await swollen();
  // The old one works on while the new one starts.
  expect(types(old)).toEqual(["step", "step", "pack"]);
  expect(types(next)).toEqual(["start"]);
  next.finish(0);
  await Promise.resolve();
  expect(types(old)).toEqual(["step", "step", "pack"]);
  old.finish(2);
  expect((await packed).age).toBe(1);
  expect(types(old)).toEqual(["step", "step", "pack", "lend"]);
  // Tree 3 is about to be let go, and moves for the work it may have before.
  expect(next.messages[1]).toMatchObject({ type: "take", specIds: [5, 3] });
  expect(old.ended).toBe(false);
  next.finish(1);
  await vi.waitFor(() => expect(old.ended).toBe(true));
  expect(next.messages[2]).toMatchObject({ type: "release", specId: 3 });
});

it("keeps every tree where it was when one cannot be handed over", async () => {
  const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
  const { pool, old, next } = await swollen();
  next.finish(0);
  await Promise.resolve();
  old.finish(2);
  fail(next, 1, 5);
  await vi.waitFor(() => expect(next.ended).toBe(true));
  expect(warn).toHaveBeenCalledExactlyOnceWith("Tree 5 keeps its worker: no room");
  expect(old.ended).toBe(false);
  expect(types(old).slice(3)).toEqual(["lend", "release"]);
  old.finish(4);
  // No other try while tree 5 is there; the next once it stands.
  void pool.stepTree(7, "{oak}", 1);
  old.finish(5);
  expect(workers).toHaveLength(2);
  pool.rest(5);
  old.finish(6);
  void pool.stepTree(7, "", 2);
  old.finish(7);
  expect(workers).toHaveLength(3);
  warn.mockRestore();
});

it("replaces two workers at a time, and the others work on", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(3);
  TestWorker.spare = 801 * 1024 * 1024;
  for (const year of [1, 2]) for (const id of [0, 1, 2]) void pool.stepTree(id, "{}", year);
  const olds = workers.slice(0, 3);
  for (const old of olds) old.finish(0);
  expect(workers).toHaveLength(5);
  expect(olds.map(types)).toEqual([["step", "step"], ["step", "step"], ["step", "step"]]);
  // One is done: the third's turn comes at once, with no other reply.
  workers[3].finish(0);
  await Promise.resolve();
  olds[0].finish(1);
  workers[3].finish(1);
  await vi.waitFor(() => expect(olds[0].ended).toBe(true));
  expect(workers).toHaveLength(6);
  expect(types(workers[5])).toEqual(["start"]);
});

it("replaces the worker with the most room, once all together have too much", async () => {
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(3);
  for (const year of [1, 2]) for (const id of [0, 1, 2]) void pool.stepTree(id, "{}", year);
  const olds = workers.slice(0, 3);
  for (const [i, mebibytes] of [200, 500, 80].entries()) {
    TestWorker.spare = mebibytes * 1024 * 1024;
    olds[i].finish(0);
  }
  expect(workers).toHaveLength(3);
  TestWorker.spare = 101 * 1024 * 1024;
  olds[2].finish(1);
  expect(workers).toHaveLength(4);
  workers[3].finish(0);
  await Promise.resolve();
  olds[1].finish(1);
  expect(types(olds[1]).at(-1)).toBe("lend");
});

it("counts no room of a worker that keeps its trees", async () => {
  const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
  vi.stubGlobal("Worker", TestWorker);
  const pool = new LandscapeWorkerPool(2);
  for (const id of [0, 1]) void pool.stepTree(id, "{}", 1);
  TestWorker.spare = 801 * 1024 * 1024;
  workers[0].finish(0);
  workers[2].finish(0);
  await vi.waitFor(() => expect(types(workers[2])).toEqual(["start", "take"]));
  fail(workers[2], 1, 0);
  await vi.waitFor(() => expect(workers[2].ended).toBe(true));
  // Tree 0 stays for good. The other worker has little to give back.
  TestWorker.spare = 1024 * 1024;
  workers[1].finish(0);
  expect(workers.length).toBe(3);
  warn.mockRestore();
});

it("ends a move when the worker that lends its trees crashes", async () => {
  const { pool, old, next } = await swollen();
  next.finish(0);
  await Promise.resolve();
  const lost = expect(pool.stepTree(5, "", 2)).rejects.toThrow("out of memory");
  old.finish(2);
  old.onerror({ message: "out of memory" } as ErrorEvent);
  await lost;
  expect(next.ended).toBe(true);
  // The slot sends again.
  void pool.stepTree(7, "{oak}", 1);
  expect(types(old).at(-1)).toBe("step");
});

it("ends a move at a reset, and the next valley grows in the old worker", async () => {
  const { pool, old, next } = await swollen();
  next.finish(0);
  await Promise.resolve();
  old.finish(2);
  pool.clear();
  expect(next.ended).toBe(true);
  void pool.stepTree(8, "{birch}", 1).catch(() => {});
  expect(old.messages.slice(4)).toMatchObject([{ type: "clear" }, { type: "step", specId: 8 }]);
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

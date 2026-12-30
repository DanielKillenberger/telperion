import { describe, expect, it } from "vitest";
import { NORWAY_SPRUCE, OREGON_WHITE_OAK } from "telperion/presets";
import type { Family } from "telperion/presets";
import type { Submitted, WoodPicker } from "@telperion/render";
import type { CutEvent, Obstacle, WoodHit } from "@telperion/render/environment";
import { wire } from "telperion/internal/wire";
import { latestBuild } from "@telperion/render/latest-build";
import {
  FLOOR_MS,
  GROW_STEP_MS,
  WOUND_MS,
  release,
  stageRun,
  type Held,
  type Pace,
  type Scene,
  type Stage,
} from "./grow-in";
import { createMorphCoalescer, drawWithWorker, type WorkerRunner, type WorkerSubmitStage } from "./grow-worker-run";
import { GrowthRefused, GrowthWorkerClient, type WorkerLike } from "./growth-client";
import {
  validateGrowthRequest,
  validateGrowthResponse,
  type GrowthWorkerRequest,
  type GrowthWorkerResponse,
} from "./growth-protocol";

class FakeWorker implements WorkerLike {
  onmessage: ((event: MessageEvent<unknown>) => void) | null = null;
  onerror: ((event: ErrorEvent) => void) | null = null;
  readonly received: GrowthWorkerRequest[] = [];
  terminated = false;
  handler: ((msg: GrowthWorkerRequest, emit: (res: unknown) => void) => void) | null = null;

  postMessage(message: GrowthWorkerRequest): void {
    this.received.push(message);
    this.handler?.(message, (res) => {
      this.onmessage?.({ data: res } as MessageEvent<unknown>);
    });
  }

  emitRaw(raw: unknown): void {
    this.onmessage?.({ data: raw } as MessageEvent<unknown>);
  }

  fail(message: string): void {
    this.onerror?.({ message } as ErrorEvent);
  }

  terminate(): void {
    this.terminated = true;
  }
}

const OAK = OREGON_WHITE_OAK;
const aged = (age: number): Family => ({ ...OREGON_WHITE_OAK, age });
const WALL: Obstacle = { id: "wall", kind: "box", center: [3, 2, 0], size: [0.5, 4, 6], yaw: 0 };
const topped = (id: string, year: number, height = 2): CutEvent =>
  ({ id, year, region: { kind: "plane", point: [0, height, 0], outward: [0, -1, 0] } });
const under = (cuts: CutEvent[], rest: Omit<Scene, "environment"> = {}, obstacles: Obstacle[] = []): Scene =>
  ({ environment: { obstacles, cuts }, ...rest });

describe("growth-protocol validation", () => {
  it("accepts valid requests and rejects malformed or unsafe payloads", () => {
    expect(validateGrowthRequest({ type: "release" })).toEqual({ type: "release" });
    expect(validateGrowthRequest({
      type: "build",
      requestId: 1,
      familyWire: "{}",
      includeWindMaps: true,
    })).toEqual({
      type: "build",
      requestId: 1,
      familyWire: "{}",
      includeWindMaps: true,
    });
    expect(validateGrowthRequest({
      type: "step",
      requestId: 2,
      at: 3.35,
      unfolding: true,
      includeWindMaps: false,
      includePickWood: true,
    })).not.toBeNull();

    // Malformed / adversarial shapes
    expect(validateGrowthRequest(null)).toBeNull();
    expect(validateGrowthRequest([])).toBeNull();
    expect(validateGrowthRequest({ type: "unknown", requestId: 1 })).toBeNull();
    expect(validateGrowthRequest({ type: "build", requestId: 0, familyWire: "{}", includeWindMaps: true })).toBeNull();
    expect(validateGrowthRequest({ type: "build", requestId: -1, familyWire: "{}", includeWindMaps: true })).toBeNull();
    expect(validateGrowthRequest({ type: "build", requestId: 1.5, familyWire: "{}", includeWindMaps: true })).toBeNull();
    expect(validateGrowthRequest({ type: "growTo", requestId: 1, age: Number.NaN })).toBeNull();
    expect(validateGrowthRequest({ type: "growTo", requestId: 1, age: -5 })).toBeNull();
    expect(validateGrowthRequest({ type: "step", requestId: 1, at: Infinity, unfolding: true, includeWindMaps: false, includePickWood: false })).toBeNull();
    expect(validateGrowthRequest({ type: "step", requestId: 1, at: 1, unfolding: "yes", includeWindMaps: false, includePickWood: false })).toBeNull();
  });

  it("accepts valid responses and rejects malformed payloads", () => {
    const buf = new ArrayBuffer(8);
    expect(validateGrowthResponse({
      type: "packet",
      requestId: 3,
      buffer: buf,
      committed: 4,
      horizon: 10,
    })).toEqual({
      type: "packet",
      requestId: 3,
      buffer: buf,
      committed: 4,
      horizon: 10,
    });
    expect(validateGrowthResponse({
      type: "cut",
      requestId: 4,
      outcome: { severed: 2, removedSegments: 10, removedCarbon: 1.5, removedReserve: 0.2 },
    })).not.toBeNull();

    expect(validateGrowthResponse(null)).toBeNull();
    expect(validateGrowthResponse({ type: "packet", requestId: 1, buffer: [1, 2, 3] })).toBeNull();
    expect(validateGrowthResponse({ type: "packet", requestId: 1, buffer: buf, pickBuffer: "bad" })).toBeNull();
    expect(validateGrowthResponse({ type: "packet", requestId: 1, buffer: buf, committed: -1 })).toBeNull();
    expect(validateGrowthResponse({ type: "begun", requestId: 1, horizon: 1.5 })).toBeNull();
    expect(validateGrowthResponse({ type: "cut", requestId: 1, outcome: { severed: -1, removedSegments: 0, removedCarbon: 0, removedReserve: 0 } })).toBeNull();
    expect(validateGrowthResponse({ type: "error", requestId: 1, message: 42 })).toBeNull();
  });
});

describe("GrowthWorkerClient", () => {
  it("stops a pending build without waiting and starts fresh for the next tree", async () => {
    const workers: FakeWorker[] = [];
    const client = new GrowthWorkerClient(() => {
      const worker = new FakeWorker();
      workers.push(worker);
      return worker;
    });
    const pending = client.build("{}", false);
    client.stop();
    expect(workers[0].terminated).toBe(true);
    await expect(pending).rejects.toThrow("disposed");
    client.warm();
    expect(workers).toHaveLength(2);
    client.dispose();
  });

  it("tells a tree the generator refuses from a worker that failed", async () => {
    const worker = new FakeWorker(), client = new GrowthWorkerClient(() => worker);
    const refused = client.build("{}", false);
    worker.emitRaw({ type: "error", requestId: 1, message: "no such tree" });
    await expect(refused).rejects.toBeInstanceOf(GrowthRefused);
    const failed = client.build("{}", false);
    worker.emitRaw({ type: "error", requestId: 2, message: "module did not start", fault: true });
    await expect(failed).rejects.not.toBeInstanceOf(GrowthRefused);
  });

  it("starts nothing and breaks nothing where a worker made ahead cannot start; the first tree asked for says so", async () => {
    const client = new GrowthWorkerClient(() => { throw Error("no worker here"); });
    client.warm();
    await expect((async () => client.glimpse("{}"))()).rejects.toThrow("no worker here");
  });

  it("rejects malformed replies matching a pending requestId, enforces per-op fields, and recovers after worker error", async () => {
    const workers: FakeWorker[] = [];
    const client = new GrowthWorkerClient(() => {
      const w = new FakeWorker();
      workers.push(w);
      return w;
    });

    const p1 = client.build("{}", false);
    // Unrelated malformed messages must be ignored without rejecting p1.
    workers[0].emitRaw(null);
    workers[0].emitRaw({ type: "error", requestId: 999, message: "wrong id" });

    // Malformed reply carrying p1's requestId must reject p1 rather than hanging forever.
    workers[0].emitRaw({ type: "packet", requestId: 1, buffer: "not-an-arraybuffer" });
    await expect(p1).rejects.toThrow("Malformed studio growth worker response.");

    // Missing required operation fields must reject instead of substituting 0.
    const pGrow = client.growTo(5);
    workers[0].emitRaw({ type: "ok", requestId: 2 });
    await expect(pGrow).rejects.toThrow("omitted committed year");

    const pStep = client.step(5, false, false, true);
    workers[0].emitRaw({ type: "packet", requestId: 3, buffer: new ArrayBuffer(4), committed: 5, horizon: 10 });
    await expect(pStep).rejects.toThrow("omitted requested wood-pick snapshot");

    // Worker crash rejects in-flight request and resets worker for recovery.
    const pCrash = client.build("{}", false);
    workers[0].fail("wasm trapped");
    await expect(pCrash).rejects.toThrow("wasm trapped");
    expect(workers[0].terminated).toBe(true);

    // Next request spawns a fresh worker and succeeds.
    const p2 = client.build("{}", true);
    expect(workers).toHaveLength(2);
    const req = workers[1].received[0];
    expect(req.type).toBe("build");
    const out = new ArrayBuffer(16);
    workers[1].emitRaw({ type: "packet", requestId: (req as { requestId: number }).requestId, buffer: out });
    expect(await p2).toBe(out);

    client.dispose();
    expect(workers[1].terminated).toBe(true);
  });
});

describe("drawWithWorker pipelining, cancellation, and environment cuts", () => {
  function harness(horizon = 3) {
    const log: string[] = [];
    let committed = 0;
    const fake = new FakeWorker();
    fake.handler = (msg, emit) => {
      if (msg.type === "release") {
        log.push("worker:release");
        committed = 0;
        return;
      }
      if (msg.type === "build") {
        log.push(`worker:build wind=${msg.includeWindMaps}`);
        const buf = new ArrayBuffer(4);
        new Uint32Array(buf)[0] = 999;
        queueMicrotask(() => emit({ type: "packet", requestId: msg.requestId, buffer: buf } satisfies GrowthWorkerResponse));
        return;
      }
      if (msg.type === "beginGrowth") {
        log.push("worker:begin");
        committed = 0;
        queueMicrotask(() => emit({ type: "begun", requestId: msg.requestId, horizon } satisfies GrowthWorkerResponse));
        return;
      }
      if (msg.type === "setObstacles") {
        const obs = JSON.parse(msg.obstaclesJson) as Obstacle[];
        log.push(`worker:obstacles ${obs.map((o) => o.id).join(",")}`);
        queueMicrotask(() => emit({ type: "ok", requestId: msg.requestId } satisfies GrowthWorkerResponse));
        return;
      }
      if (msg.type === "growTo") {
        committed = Math.max(committed, Math.floor(msg.age + 0.25)); // its buds open in the last quarter
        log.push(`worker:growTo ${msg.age}`);
        queueMicrotask(() => emit({ type: "ok", requestId: msg.requestId, committed } satisfies GrowthWorkerResponse));
        return;
      }
      if (msg.type === "cut") {
        const region = JSON.parse(msg.regionJson) as CutEvent["region"];
        if (region.kind === "plane" && region.point[1] < 0) {
          queueMicrotask(() => emit({ type: "error", requestId: msg.requestId, message: "the cut leaves no tree" } satisfies GrowthWorkerResponse));
          return;
        }
        log.push(`worker:cut at ${committed}`);
        queueMicrotask(() => emit({
          type: "cut",
          requestId: msg.requestId,
          outcome: { severed: 1, removedSegments: committed, removedCarbon: 0, removedReserve: 0 },
        } satisfies GrowthWorkerResponse));
        return;
      }
      if (msg.type === "step") {
        committed = Math.max(committed, msg.unfolding ? Math.ceil(msg.at) : Math.floor(msg.at + 0.25));
        log.push(`worker:step ${msg.at} unfold=${msg.unfolding} wind=${msg.includeWindMaps} pick=${msg.includePickWood}`);
        const buf = new ArrayBuffer(8);
        new Float64Array(buf)[0] = msg.at;
        const pickBuffer = msg.includePickWood ? new ArrayBuffer(4) : undefined;
        queueMicrotask(() => emit({
          type: "packet",
          requestId: msg.requestId,
          buffer: buf,
          committed,
          horizon,
          ...(pickBuffer !== undefined && { pickBuffer }),
        } satisfies GrowthWorkerResponse));
      }
    };

    const client = new GrowthWorkerClient(() => fake);
    const submittedAges: number[] = [];
    const stage: WorkerSubmitStage = {
      expect: () => {},
      submitStudio: (_family, packet) => {
        const at = packet.byteLength === 8 ? new Float64Array(packet.buffer)[0] : new Uint32Array(packet.buffer)[0];
        submittedAges.push(at);
        log.push(`gpu:submit ${at}`);
        return { foliageInstances: at, floretInstances: 0, bounds: { min: [0, 0, 0], max: [1, 1, 1] }, height: 1 };
      },
      shown: async () => { log.push("gpu:shown"); },
    };
    const fakeHit: WoodHit = {
      segment: 7,
      fraction: 0.5,
      drawn: [0, 1, 0],
      axis: [0, 1, 0],
      radius: 0.1,
      distance: 2,
    };
    let pickerDisposed = 0;
    const runner: WorkerRunner = {
      worker: client,
      windActive: () => true,
      makePicker: (): WoodPicker => ({
        pickWood: () => fakeHit,
        dispose: () => { pickerDisposed += 1; },
      }),
    };
    const waits: number[] = [];
    const pace = (current = () => true): Pace => ({
      current,
      drawn: (at, _, wound) => { log.push(`pace:drawn ${at}${wound ? " wound" : ""}`); },
      wait: async (ms) => {
        waits.push(ms);
        log.push(`pace:wait ${Math.round(ms)}`);
        await Promise.resolve();
      },
    });
    const held: Held = { growth: null, family: null, scene: null };
    return { log, fake, client, stage, runner, pace, held, waits, submittedAges, fakeHit, pickerDisposed: () => pickerDisposed };
  }

  it("retains the worker across forward steps, restarting on rewind and seed edits", async () => {
    const { log, stage, runner, pace, held, submittedAges } = harness();
    const scene = under([]);
    const build = (family: Family) => drawWithWorker(stage, held, "build", family, pace(), runner, scene);
    await build(aged(1));
    await build(aged(2));
    await build(aged(3));
    expect(submittedAges).toEqual([1, 2, 3]);
    expect(log.filter(line => line === "worker:begin")).toHaveLength(1);
    await build(aged(2));
    const other = aged(3);
    await build({ ...other, skeleton: { ...other.skeleton, seed: other.skeleton.seed + 1 } });
    expect(log.filter(line => line === "worker:begin")).toHaveLength(3);
    expect(submittedAges).toEqual([1, 2, 3, 2, 3]);
  });

  it("drops an unfinished forward year when paused", async () => {
    const { stage, runner, pace, held, submittedAges } = harness();
    await drawWithWorker(stage, held, "build", aged(1), pace(), runner, under([]));
    let current = true;
    const next = drawWithWorker(stage, held, "build", aged(2), pace(() => current), runner, under([]));
    current = false;
    expect(await next).toBeNull();
    expect(submittedAges).toEqual([1]);
    const session = held.growth;
    expect(session?.committed()).toBe(2);
    await drawWithWorker(stage, held, "build", aged(2), pace(), runner, under([]));
    expect(held.growth).toBe(session);
    expect(submittedAges).toEqual([1, 2]);
  });

  it("pipelines step k+1 in the worker before waiting out step k's pacing floor", async () => {
    const { log, stage, runner, pace, held, waits } = harness(2);
    await drawWithWorker(stage, held, "grow", aged(2), pace(), runner);

    // Step 0.7 MUST be requested from the worker BEFORE pace:wait for step 0.35!
    const step0 = log.indexOf("worker:step 0.35 unfold=true wind=true pick=false");
    const step1 = log.indexOf("worker:step 0.7 unfold=true wind=true pick=false");
    const gpu0 = log.indexOf("gpu:submit 0.35");
    const wait0 = log.findIndex((l) => l.startsWith("pace:wait "));
    expect(step0).toBeGreaterThan(-1);
    expect(step1).toBeGreaterThan(step0);
    expect(step1).toBeLessThan(gpu0);
    expect(gpu0).toBeLessThan(wait0);
    expect(waits).toHaveLength(5);
    expect(waits.every((w) => w <= GROW_STEP_MS && w >= 0)).toBe(true);

    // Playing the year submits as many trees as it has months.
    log.length = 0;
    waits.length = 0;
    await drawWithWorker(stage, held, "year", structuredClone(aged(2)), pace(), runner);
    // The year begins at the tree of the summer before, grown from its seed.
    expect(log).toContain("worker:begin");
    expect(log.filter((l) => l.startsWith("gpu:submit"))).toHaveLength(12);
    expect(waits).toHaveLength(11);
    expect(waits.every((w) => w <= FLOOR_MS && w >= 0)).toBe(true);
  });

  it.each(["grow", "year"] as const)("holds a %s's first step, wound and all, until its picture is drawn", async (kind) => {
    const { log, stage, runner, pace, held } = harness(2);
    let draw!: () => void;
    let current = true;
    stage.shown = () => new Promise((resolve) => { draw = resolve; });
    // Year 1 of a grow-in is reached at once when it goes on from year 0.9.
    const scene = kind === "grow" ? { ...under([topped("top", 1)]), from: 0.9 } : under([]);
    const run = drawWithWorker(stage, held, kind, aged(2), pace(() => current), runner, scene);
    const submits = () => log.filter((line) => line.startsWith("gpu:submit")).length;
    const waits = () => log.filter((line) => line.startsWith("pace:wait") && line !== "pace:wait 32").length;
    const settle = () => new Promise((resolve) => setTimeout(resolve, 5));
    await settle();
    expect([submits(), waits()]).toEqual([1, 0]);
    expect(log.some((line) => line.startsWith("worker:cut"))).toBe(false);
    draw();
    await settle();
    expect([submits(), waits()]).toEqual([2, 1]);
    // A run nobody wants any more ends on the picture it waits for.
    current = false;
    draw();
    expect(await run).toBeNull();
    expect([submits(), waits()]).toEqual([2, 1]);
  });

  it("cancels stale worker requests cleanly under latest-wins without uploading stale buffers", async () => {
    const uploaded: string[] = [];
    const deferred: { req: GrowthWorkerRequest; resolve: () => void }[] = [];
    const fake = new FakeWorker();
    fake.handler = (msg, emit) => {
      if (msg.type === "build") {
        deferred.push({
          req: msg,
          resolve: () => {
            const buf = new ArrayBuffer(4);
            emit({ type: "packet", requestId: msg.requestId, buffer: buf } satisfies GrowthWorkerResponse);
          },
        });
      }
    };
    const client = new GrowthWorkerClient(() => fake);
    const held: Held = { growth: null, family: null, scene: null };
    const stage: WorkerSubmitStage = {
      expect: () => {},
      submitStudio: (family) => {
        uploaded.push(family.age === OAK.age ? "oak" : "spruce");
        return { foliageInstances: 1, floretInstances: 0, bounds: { min: [0, 0, 0], max: [1, 1, 1] }, height: 1 };
      },
      shown: async () => {},
    };
    const runner: WorkerRunner = { worker: client, windActive: () => false };
    const queue = latestBuild(async (family: Family, current) => {
      const res = await drawWithWorker(stage, held, "build", family, {
        current,
        drawn: () => {},
        wait: async () => {},
      }, runner);
      if (res === null) throw new Error("abandoned");
      return res;
    });

    const outcomes: string[] = [];
    queue.submit(OAK, () => outcomes.push("oak:ok"), () => outcomes.push("oak:err"));
    queue.submit(NORWAY_SPRUCE, () => outcomes.push("spruce:ok"), () => outcomes.push("spruce:err"));
    queue.submit({ ...NORWAY_SPRUCE, age: 12 }, () => outcomes.push("spruce12:ok"), () => outcomes.push("spruce12:err"));

    // First build resolves after being superseded: MUST NOT upload to GPU!
    expect(deferred).toHaveLength(1);
    deferred[0].resolve();
    await new Promise((r) => setTimeout(r, 10));
    expect(uploaded).toEqual([]);

    // Coalesced latest request (spruce age 12) runs next and uploads once!
    expect(deferred).toHaveLength(2);
    deferred[1].resolve();
    await new Promise((r) => setTimeout(r, 10));
    expect(uploaded).toEqual(["spruce"]);
    expect(outcomes).toEqual(["spruce12:ok"]);
  });

  it("preserves fn-16 environment obstacles, wound frames, cancel-before-cut, and synchronous pickWood", async () => {
    const { log, stage, runner, pace, held, waits, fakeHit, pickerDisposed } = harness(4);
    const cuts = [topped("top", 3)];
    const wounds: number[] = [];
    const cutEvents: string[] = [];

    // 1. Scene build hydrates synchronous WoodPicker from transferred pickBuffer.
    await drawWithWorker(stage, held, "build", aged(4), {
      ...pace(),
      cut: (ev) => cutEvents.push(ev.id),
    }, runner, under(cuts, {}, [WALL]));
    expect(cutEvents).toEqual(["top"]);
    expect(log).toContain("worker:obstacles wall");
    expect(held.growth?.pickWood({ origin: [0, 1, 5], direction: [0, 0, -1] }, 0.05)).toEqual(fakeHit);

    // 2. Grow-in shows wound frame at year 3, waits WOUND_MS, then cuts once.
    log.length = 0;
    waits.length = 0;
    await drawWithWorker(stage, held, "grow", aged(4), {
      ...pace(),
      drawn: (at, _, wound) => { if (wound) wounds.push(at); },
    }, runner, under(cuts));
    expect(wounds).toEqual([3]);
    expect(waits).toContain(WOUND_MS);
    expect(log.filter((l) => l.startsWith("worker:cut"))).toEqual(["worker:cut at 3"]);
    expect(pickerDisposed()).toBe(1);

    // 3. Cancelling during wound pause leaves cut unapplied on held session.
    log.length = 0;
    let sawWound = false;
    const stopped = await drawWithWorker(stage, held, "grow", aged(4), {
      current: () => !sawWound,
      drawn: (_at, _sub, wound) => { if (wound) sawWound = true; },
      wait: async () => {},
    }, runner, under([topped("top", 2)]));
    expect(stopped).toBeNull();
    expect(log.filter((l) => l.startsWith("worker:cut"))).toEqual([]);
    expect(held.scene!.applied).toEqual([]);

    // Releasing disposes worker session cleanly.
    release(held);
    expect(held.growth).toBeNull();
    expect(wire(aged(4))).toBeTruthy();
  });

  it("handles a prefetched step rejecting during pacing wait without unhandledRejection", async () => {
    const fake = new FakeWorker();
    let steps = 0;
    fake.handler = (msg, emit) => {
      if (msg.type === "beginGrowth") {
        queueMicrotask(() => emit({ type: "begun", requestId: msg.requestId, horizon: 2 } satisfies GrowthWorkerResponse));
      } else if (msg.type === "step") {
        steps += 1;
        if (steps === 1) {
          queueMicrotask(() => emit({
            type: "packet",
            requestId: msg.requestId,
            buffer: new ArrayBuffer(8),
            committed: 1,
            horizon: 2,
          } satisfies GrowthWorkerResponse));
        } else {
          // Rejects immediately while step 0 is still inside pace.wait!
          queueMicrotask(() => emit({
            type: "error",
            requestId: msg.requestId,
            message: "worker step failed mid-wait",
          } satisfies GrowthWorkerResponse));
        }
      }
    };
    const unhandled: unknown[] = [];
    const onUnhandled = (reason: unknown) => { unhandled.push(reason); };
    process.on("unhandledRejection", onUnhandled);
    try {
      const client = new GrowthWorkerClient(() => fake);
      const held: Held = { growth: null, family: null, scene: null };
      const stage: WorkerSubmitStage = {
        expect: () => {},
        submitStudio: () => ({ foliageInstances: 1, floretInstances: 0, bounds: { min: [0, 0, 0], max: [1, 1, 1] }, height: 1 }),
        shown: async () => {},
      };
      await expect(drawWithWorker(stage, held, "grow", aged(2), {
        current: () => true,
        drawn: () => {},
        wait: () => new Promise((resolve) => setTimeout(resolve, 20)),
      }, { worker: client, windActive: () => false })).rejects.toThrow("worker step failed mid-wait");
      expect(unhandled).toEqual([]);
    } finally {
      process.off("unhandledRejection", onUnhandled);
    }
  });

  it("marks playback busy synchronously in stageRun before the first worker frame arrives", async () => {
    let resolveStep!: () => void;
    const fake = new FakeWorker();
    fake.handler = (msg, emit) => {
      if (msg.type === "beginGrowth") {
        queueMicrotask(() => emit({ type: "begun", requestId: msg.requestId, horizon: 1 } satisfies GrowthWorkerResponse));
      } else if (msg.type === "step") {
        resolveStep = () => emit({
          type: "packet",
          requestId: msg.requestId,
          buffer: new ArrayBuffer(8),
          committed: 1,
          horizon: 1,
        } satisfies GrowthWorkerResponse);
      }
    };
    const client = new GrowthWorkerClient(() => fake);
    const held: Held = { growth: null, family: null, scene: null };
    const growingStates: (string | null)[] = [];
    const stage: Stage = {
      setTree: () => { throw new Error("unused"); },
      beginGrowth: () => { throw new Error("unused"); },
      waiting: () => false,
      frame: () => { throw new Error("unexpected frame"); },
      orbit: () => null,
      expect: () => {},
      submitStudio: () => ({ foliageInstances: 10, floretInstances: 0, bounds: { min: [0, 0, 0], max: [1, 1, 1] }, height: 1 }),
      shown: async () => {},
    };
    const run = stageRun(stage, held, (p) => ({ ...OAK, age: p.family.age }), {
      growing: (label) => growingStates.push(label),
      built: () => {},
    }, { worker: client, windActive: () => false });

    const done = run({ params: { family: { age: 1 } }, kind: "year" }, () => true);
    // Synchronously busy before any worker reply!
    expect(growingStates[0]).toBe("Playing year…");
    await new Promise((r) => setTimeout(r, 10));
    resolveStep();
    await done;
    expect(growingStates.at(-1)).toBeNull();
  });

  it("coalesces sustained rapid Space Map drags without starving intermediate previews", async () => {
    const painted: number[] = [];
    const coalescer = createMorphCoalescer<number>((value, done) => {
      let cancelled = false;
      const timer = setTimeout(() => {
        if (cancelled) return;
        painted.push(value);
        done();
      }, 40);
      return () => {
        cancelled = true;
        clearTimeout(timer);
      };
    });

    // Simulate pointer updates every 25 ms while worker builds take 40 ms.
    for (let i = 1; i <= 6; i += 1) {
      coalescer.schedule(i);
      await new Promise((r) => setTimeout(r, 25));
    }
    await new Promise((r) => setTimeout(r, 100));

    // Must paint multiple intermediate previews during the drag AND finish on final position 6!
    expect(painted.length).toBeGreaterThanOrEqual(3);
    expect(painted[0]).toBe(1);
    expect(painted.at(-1)).toBe(6);
  });
});

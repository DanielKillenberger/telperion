import type { Family } from "telperion/presets";
import { createWoodPicker, type Growth, type Submitted, type WoodPicker } from "@telperion/render";
import { wire } from "telperion/internal/wire";
import { isOpen, OPEN_SKY, type CutEvent } from "@telperion/render/environment";
import type { GrowthClient, StepPacket } from "./growth-client";
import {
  FLOOR_MS,
  LAST_YEAR,
  GROW_STEP_MS,
  WOUND_MS,
  growInAges,
  ordered,
  release,
  reusable,
  yearAges,
  type Held,
  type Kind,
  type Pace,
  type Scene,
} from "./grow-in";

/* ------------------------------------------------------------------ *
 * WORKER-DECOUPLED PIPELINED GROWTH RUNNER
 *
 * Keeps all CPU botanical growth, environment pruning cuts, mass grid
 * binning, and wind limb-map construction on the dedicated Web Worker
 * while the WebGPU render loop runs uninterrupted on the main thread.
 *
 * During `grow in` and `play the year`, step `k+1` is prefetched in
 * the worker while step `k` displays during its pacing floor, so each
 * frame swaps in ~1-2 ms without stalling wind or camera orbit.
 * ------------------------------------------------------------------ */

const NOTE_MS = 32;

export interface WorkerSubmitStage {
  expect(family: Family): void;
  submitStudio(family: Family, packet: Uint8Array): Submitted;
  shown(current: () => boolean): Promise<void>;
}

/** Where a grown tree goes up, once it is there. */
type Staged = WorkerSubmitStage | Promise<WorkerSubmitStage>;

export interface WorkerRunner {
  worker: GrowthClient;
  windActive(): boolean;
  makePicker?(bytes: Uint8Array): WoodPicker;
}

interface WorkerGrowthHandle extends Growth {
  setCommitted(committed: number): void;
  setPicker(picker: WoodPicker | null): void;
}

function makeHandle(worker: GrowthClient, horizon: number): WorkerGrowthHandle {
  let committed = 0;
  let picker: WoodPicker | null = null;
  const unsupported = (): never => {
    throw new Error("worker-backed growth runs through drawWithWorker");
  };
  return {
    committed: () => committed,
    horizon: () => horizon,
    setCommitted: (value: number) => { committed = value; },
    setPicker: (next: WoodPicker | null) => {
      picker?.dispose();
      picker = next;
    },
    growTo: unsupported,
    draw: unsupported,
    drawUnfolding: unsupported,
    setObstacles: unsupported,
    cut: unsupported,
    pickWood: (ray, tolerance) => picker?.pickWood(ray, tolerance) ?? null,
    dispose: () => {
      picker?.dispose();
      picker = null;
      worker.release();
    },
  };
}

function isWorkerHandle(growth: Growth | null): growth is WorkerGrowthHandle {
  return growth !== null && "setCommitted" in growth && "setPicker" in growth;
}

function swallow(promise: Promise<unknown> | null): void {
  promise?.catch(() => {});
}

/** Marks a prefetched worker promise as observed immediately so a rejection
 *  during a pacing wait or unmount never emits an unhandledrejection, while
 *  still propagating the original error when awaited by the next iteration. */
function prefetch<T>(promise: Promise<T>): Promise<T> {
  promise.catch(() => {});
  return promise;
}

/** Non-starving latest-wins coalescer for continuous Space Map / blend drags:
 *  lets the currently running preview build finish and paint on screen, while
 *  collapsing all intermediate drag points into one trailing build so the final
 *  pointer position always wins without starving live morph previews. */
export function createMorphCoalescer<T>(
  run: (value: T, done: () => void) => () => void,
) {
  let activeCancel: (() => void) | null = null;
  let queued: T | null = null;
  let hasQueued = false;

  const start = (value: T): void => {
    let settled = false;
    const finish = (): void => {
      if (settled) return;
      settled = true;
      activeCancel = null;
      if (hasQueued) {
        const next = queued as T;
        queued = null;
        hasQueued = false;
        start(next);
      }
    };
    activeCancel = run(value, finish);
  };

  return {
    schedule(value: T): void {
      if (activeCancel !== null) {
        queued = value;
        hasQueued = true;
        return;
      }
      start(value);
    },
    cancel(): void {
      queued = null;
      hasQueued = false;
      const stop = activeCancel;
      activeCancel = null;
      stop?.();
    },
  };
}

function hasCutDue(cuts: readonly CutEvent[], madeCount: number, at: number, before: boolean): boolean {
  const next = cuts[madeCount];
  if (!next) return false;
  return next.year < at || (!before && next.year === at);
}

async function advanceCuts(
  runner: WorkerRunner,
  held: Held,
  handle: WorkerGrowthHandle,
  made: string[],
  cuts: readonly CutEvent[],
  at: number,
  before: boolean,
  pace: Pace,
): Promise<boolean> {
  for (const cut of cuts.slice(made.length)) {
    if (cut.year > at || (before && cut.year === at)) break;
    if (handle.committed() < cut.year) {
      const committed = await runner.worker.growTo(cut.year);
      handle.setCommitted(committed);
      if (!pace.current()) {
        release(held);
        return false;
      }
    }
    const outcome = await runner.worker.cut(cut.region);
    made.push(JSON.stringify(cut));
    if (!pace.current()) {
      release(held);
      return false;
    }
    pace.cut?.(cut, outcome);
  }
  return true;
}

async function drawSceneWithWorker(
  staged: Staged,
  held: Held,
  kind: Kind,
  family: Family,
  pace: Pace,
  scene: Scene,
  runner: WorkerRunner,
): Promise<Submitted | null> {
  const { obstacles } = scene.environment;
  const cuts = ordered(scene.environment.cuts);
  for (const cut of cuts) {
    if (!Number.isInteger(cut.year) || cut.year < 1) {
      throw new Error(`cut "${cut.id}": year ${cut.year} must be a whole year from 1`);
    }
  }
  const horizon = family.age;
  const before = kind === "build" && scene.seek?.before === true;
  const ages =
    kind === "build"
      ? [scene.seek?.at ?? horizon]
      : kind === "grow"
        ? growInAges(horizon).filter((at) => at > (scene.from ?? 0))
        : yearAges(horizon);
  // Age is the requested draw, not part of a retained specimen's identity.
  const key = wire({ ...family, age: LAST_YEAR });
  const standing = JSON.stringify(obstacles);
  const makePicker = runner.makePicker ?? createWoodPicker;
  const unfolding = kind === "grow";
  const stepMs = kind === "grow" ? GROW_STEP_MS : FLOOR_MS;
  let inFlight: Promise<StepPacket> | null = null;

  try {
    const canReuse =
      isWorkerHandle(held.growth) &&
      !(kind === "grow" && scene.from === undefined) &&
      reusable(held, key, standing, cuts, ages[0], before, unfolding);
    if (!canReuse) {
      release(held);
      const h = await runner.worker.beginGrowth(key);
      if (!pace.current()) {
        runner.worker.release();
        return null;
      }
      const handle = makeHandle(runner.worker, h);
      Object.assign(held, { growth: handle, family: key, scene: { obstacles: standing, applied: [] } });
      if (obstacles.length > 0) {
        await runner.worker.setObstacles(obstacles);
        if (!pace.current()) {
          release(held);
          return null;
        }
      }
      if (ages[0] > 1 && pace.note && !isOpen(scene.environment)) {
        pace.note(`growing to year ${Math.ceil(ages[0])}`);
        await pace.wait(NOTE_MS);
        if (!pace.current()) {
          release(held);
          return null;
        }
      }
    }

    const handle = held.growth as WorkerGrowthHandle;
    const made = held.scene!.applied;
    let last: Submitted | null = null;

    for (let i = 0; i < ages.length; i += 1) {
      const at = ages[i];
      if (!pace.current()) {
        swallow(inFlight);
        release(held);
        return null;
      }

      const cutHere = kind === "grow" && cuts.slice(made.length).some((cut) => cut.year === at);
      if (cutHere) {
        // Show the uncut tree first and hold for WOUND_MS before applying the cut,
        // so cancelling during the wound hold leaves the cut unapplied.
        if (!(await advanceCuts(runner, held, handle, made, cuts, at, true, pace))) return null;
        const uncut = await runner.worker.step(at, unfolding, runner.windActive(), false);
        const stage = await staged;
        if (!pace.current()) {
          release(held);
          return null;
        }
        last = stage.submitStudio(family, new Uint8Array(uncut.buffer));
        handle.setCommitted(uncut.committed);
        pace.drawn(at, last, true);
        await stage.shown(pace.current);
        if (!pace.current()) return null;
        await pace.wait(WOUND_MS);
        if (!pace.current()) return null;
      }

      if (inFlight === null) {
        if (!(await advanceCuts(runner, held, handle, made, cuts, at, before, pace))) return null;
      }

      const includePick = kind === "build" && (!isOpen(scene.environment) || !!scene.seek);
      const packet =
        inFlight !== null
          ? await inFlight
          : await runner.worker.step(at, unfolding, runner.windActive(), includePick);
      inFlight = null;
      const stage = await staged;

      if (!pace.current()) {
        // A cancelled plain step is still usable on resume. No picker, cuts
        // or prefetched draws can be out of sync with this packet.
        if (kind === "build" && !includePick) handle.setCommitted(packet.committed);
        else release(held);
        return null;
      }

      // Prefetch the next step in parallel only when no cut is due at/before it.
      const nextAt = ages[i + 1];
      const nextHasCut =
        nextAt !== undefined &&
        (hasCutDue(cuts, made.length, nextAt, before) ||
          (kind === "grow" && cuts.slice(made.length).some((cut) => cut.year === nextAt)));
      if (nextAt !== undefined && !nextHasCut) {
        inFlight = prefetch(runner.worker.step(nextAt, unfolding, runner.windActive(), false));
      }

      last = stage.submitStudio(family, new Uint8Array(packet.buffer));
      handle.setCommitted(packet.committed);
      if (packet.pickBuffer !== undefined) {
        handle.setPicker(makePicker(new Uint8Array(packet.pickBuffer)));
      }
      pace.drawn(at, last);

      if (nextAt !== undefined) {
        // A step's time on screen starts with its picture, which the first of
        // a visit's trees waits for while the browser compiles its programs.
        await stage.shown(pace.current);
        if (pace.current()) await pace.wait(stepMs);
        if (!pace.current()) {
          swallow(inFlight);
          inFlight = null;
          if (nextAt !== undefined && !nextHasCut) release(held);
          return null;
        }
      }
    }
    return last;
  } catch (error) {
    swallow(inFlight);
    release(held);
    throw error;
  }
}

/** Worker-decoupled counterpart of `draw`: runs all CPU growth and packing in
 *  the Web Worker and submits transferred buffers to `stage.submitStudio`. The
 *  stage may still be on its way: the tree grows meanwhile. */
export async function drawWithWorker(
  staged: Staged,
  held: Held,
  kind: Kind,
  family: Family,
  pace: Pace,
  runner: WorkerRunner,
  scene?: Scene,
): Promise<Submitted | null> {
  // What the tree is drawn through compiles while it grows. A stage that
  // cannot be had is reported where the tree goes up.
  Promise.resolve(staged).then((stage) => stage.expect(family)).catch(() => {});
  // Only one-shot previews (Blend) have no scene to retain.
  if (!scene && kind === "build") {
    release(held);
    const buffer = await runner.worker.build(wire(family), runner.windActive());
    const stage = await staged;
    if (!pace.current()) return null;
    return stage.submitStudio(family, new Uint8Array(buffer));
  }
  return drawSceneWithWorker(staged, held, kind, family, pace, scene ?? { environment: OPEN_SKY }, runner);
}

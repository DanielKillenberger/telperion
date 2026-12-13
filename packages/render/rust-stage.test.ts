import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Renderer, SceneRow } from "./render";
import { OREGON_WHITE_OAK } from "telperion/presets";

const state = vi.hoisted(() => ({
  wind: 0,
  touched: false,
  frames: 0,
  inFlight: false,
  failed: false,
  onResize: undefined as (() => void) | undefined,
}));

vi.mock("./render", () => ({
  createRenderer: async (_canvas: HTMLCanvasElement, onResize?: () => void): Promise<Renderer> => {
    state.onResize = onResize;
    return {
      setTree: () => ({ foliageInstances: 1, bounds: { min: [0, 0, 0], max: [1, 1, 1] } }),
      beginGrowth: () => ({
        committed: () => 1,
        horizon: () => 5,
        growTo: (age: number) => age,
        draw: () => ({ foliageInstances: 1, bounds: { min: [0, 0, 0], max: [1, 1, 1] } }),
        dispose: () => undefined,
      }),
      setView: () => undefined,
      scene: () => ({ windStrength: state.wind }),
      setScene: (row: SceneRow) => {
        state.wind = row.windStrength ?? 0;
      },
      setContacts: (contacts) => {
        state.touched = contacts.length > 0;
      },
      hero: () => ({ position: [0, 2, 5], target: [0, 1, 0] }),
      setCamera: () => undefined,
      frame: () => {
        state.frames += 1;
        if (state.inFlight) {
          return true;
        }
        if (state.failed) {
          state.failed = false;
          return true;
        }
        return state.wind > 0 || state.touched;
      },
      stats: () => ({ drawCalls: 1, triangles: 1, woodCounted: false, instances: 1 }),
      timing: async () => ({}) as never,
      orbit: async () => ({}) as never,
      dispose: () => undefined,
    };
  },
}));

const { createStage } = await import("./rust-stage");

let nextId = 1;
const queued = new Map<number, FrameRequestCallback>();

beforeEach(() => {
  state.wind = 0;
  state.touched = false;
  state.frames = 0;
  state.inFlight = false;
  state.failed = false;
  state.onResize = undefined;
  queued.clear();
  vi.stubGlobal("requestAnimationFrame", (cb: FrameRequestCallback) => {
    const id = nextId++;
    queued.set(id, cb);
    return id;
  });
  vi.stubGlobal("cancelAnimationFrame", (id: number) => {
    queued.delete(id);
  });
});

afterEach(() => {
  vi.unstubAllGlobals();
});

function flushRaf(): number {
  const entries = [...queued.entries()];
  queued.clear();
  for (const [, cb] of entries) cb(0);
  return entries.length;
}

it("schedules zero idle rAF callbacks when calm and runs continuously only while wind > 0", async () => {
  const canvas = {
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  } as unknown as HTMLCanvasElement;

  const stage = await createStage(canvas, { onError: () => undefined });
  // Initial mount schedules one frame, then stops when calm.
  expect(flushRaf()).toBe(1);
  expect(state.frames).toBe(1);
  expect(queued.size).toBe(0);

  // State mutations schedule exactly one redraw each, then return to idle.
  stage.setTree(OREGON_WHITE_OAK);
  expect(queued.size).toBe(1);
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(0);

  const growth = stage.beginGrowth(OREGON_WHITE_OAK);
  growth.draw(1.78);
  expect(queued.size).toBe(1);
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(0);

  state.onResize?.();
  expect(queued.size).toBe(1);
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(0);

  // Turning wind on keeps rAF running every tick until turned back to 0.
  stage.setScene({ windStrength: 0.5 });
  expect(queued.size).toBe(1);
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(1);
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(1);

  stage.setScene({ windStrength: 0 });
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(0);

  // A contact in calm keeps rAF running while the renderer reports the
  // limbs still moving, and lets it go idle once they settle.
  stage.setContacts([{ centre: [1, 2, 3], radius: 0.5, push: [1, 0, 0] }]);
  expect(queued.size).toBe(1);
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(1);
  stage.setContacts([]);
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(0);

  // An in-flight calm frame that later reports an async GPU error keeps rAF
  // alive until the retry settles, then returns to idle.
  state.inFlight = true;
  stage.setTree(OREGON_WHITE_OAK);
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(1);
  state.inFlight = false;
  state.failed = true;
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(1);
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(0);

  stage.dispose();
});

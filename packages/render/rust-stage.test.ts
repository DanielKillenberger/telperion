import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Pose, Renderer, SceneRow } from "./render";
import { LAURELIN, OREGON_WHITE_OAK, TELPERION } from "telperion/presets";

const state = vi.hoisted(() => ({
  wind: 0,
  touched: false,
  frames: 0,
  inFlight: false,
  failed: false,
  onResize: undefined as (() => void) | undefined,
  trees: 0,
  pairs: 0,
  paired: false,
  refusePair: false,
  times: [] as number[],
  automatic: 0,
  cameras: [] as Pose[],
  redraw: false,
}));

vi.mock("./render", () => ({
  createRenderer: async (_canvas: HTMLCanvasElement, onResize?: () => void): Promise<Renderer> => {
    state.onResize = onResize;
    return {
      setTree: () => {
        state.trees += 1;
        state.paired = false;
        return { foliageInstances: 1, bounds: { min: [0, 0, 0], max: [1, 1, 1] } };
      },
      setPair: () => {
        if (state.refusePair) throw new Error("the second family was refused");
        state.pairs += 1;
        state.paired = true;
        const tree = { foliageInstances: 1, bounds: { min: [0, 0, 0], max: [1, 1, 1] } } as const;
        return { first: tree, second: tree };
      },
      setTime: (seconds: number) => {
        state.times.push(seconds);
        state.redraw = true;
      },
      useAutomaticTime: () => {
        state.automatic += 1;
      },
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
      hero: () => state.paired
        ? { position: [4, 2, 40], target: [4, 1, 0] }
        : { position: [0, 2, 5], target: [0, 1, 0] },
      setCamera: (pose: Pose) => {
        state.cameras.push(pose);
      },
      frame: () => {
        state.frames += 1;
        state.redraw = false;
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
  state.trees = state.pairs = state.automatic = 0;
  state.paired = state.refusePair = state.redraw = false;
  state.times = [];
  state.cameras = [];
  wall = 0;
  hidden = undefined;
  queued.clear();
  vi.stubGlobal("document", {
    addEventListener: (_type: string, listener: () => void) => { hidden = listener; },
    removeEventListener: () => { hidden = undefined; },
  });
  vi.spyOn(performance, "now").mockImplementation(() => wall);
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
  vi.restoreAllMocks();
});

/** The wall clock, in milliseconds, as both the frame stamp and
 *  `performance.now()` read it, and the page's visibility listener. */
let wall = 0;
let hidden: (() => void) | undefined;

function flushRaf(): number {
  const entries = [...queued.entries()];
  queued.clear();
  for (const [, cb] of entries) cb(wall);
  return entries.length;
}

/** A canvas that keeps its listeners, so a test can turn the wheel. */
function listeningCanvas() {
  const listeners = new Map<string, (event: unknown) => void>();
  const canvas = {
    addEventListener: (type: string, listener: (event: unknown) => void) => { listeners.set(type, listener); },
    removeEventListener: (type: string) => { listeners.delete(type); },
  } as unknown as HTMLCanvasElement;
  const wheel = (notches: number) => listeners.get("wheel")!({ deltaY: notches * 53, preventDefault: () => undefined });
  return { canvas, wheel, listeners };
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

it("plays, holds and seeks a pair's light inside the one frame callback and builds nothing", async () => {
  const { canvas } = listeningCanvas();
  const heard: number[] = [];
  const stage = await createStage(canvas, { onError: (message) => { throw new Error(message); }, onTime: (s) => heard.push(s) });
  flushRaf();
  expect(stage.playback()).toBeNull();
  stage.setPair(TELPERION, LAURELIN);
  flushRaf();
  expect([state.pairs, state.trees, queued.size]).toEqual([1, 0, 0]);

  // A hundred seeks between two frames reach the renderer as the last one,
  // and a held clock on a calm canvas then asks for no frame at all.
  for (let i = 1; i <= 100; i++) {
    stage.setTime(i * 0.25);
    expect(queued.size).toBe(1);
  }
  flushRaf();
  expect(state.times).toEqual([25]);
  expect(heard).toEqual([25]);
  expect(queued.size).toBe(0);
  expect(stage.playback()).toEqual({ playing: false, speed: 1, seconds: 25 });
  expect(() => stage.setTime(Number.NaN)).toThrow("finite seconds");

  // Two whole 28 s cycles at 4x: 14 s of wall clock, a frame every 100 ms,
  // one callback scheduled at a time, the seconds never wrapped.
  stage.setPlayback({ playing: true, speed: 4 });
  for (let frame = 0; frame <= 140; frame++) {
    expect(queued.size).toBe(1);
    flushRaf();
    wall += 100;
  }
  expect(stage.playback()!.seconds).toBeCloseTo(25 + 56, 9);
  expect(state.times.at(-1)).toBeCloseTo(81, 9);
  expect(state.times.every((seconds, i) => i === 0 || seconds >= state.times[i - 1])).toBe(true);

  // A change of speed goes on from the instant it is at.
  stage.setPlayback({ speed: 0.5 });
  const at = stage.playback()!.seconds;
  flushRaf();
  wall += 1000;
  flushRaf();
  expect(stage.playback()!.seconds).toBeCloseTo(at + 0.5, 9);

  // A page hidden for a minute comes back where it left, not a leap on.
  hidden?.();
  wall += 60_000;
  flushRaf();
  expect(stage.playback()!.seconds).toBeCloseTo(at + 0.5, 9);

  // Paused, the instant holds however long the wall clock runs, and the
  // loop goes quiet; a seek backwards is drawn once and held too.
  stage.setPlayback({ playing: false });
  const held = stage.playback()!.seconds;
  while (queued.size > 0) { wall += 100; flushRaf(); }
  wall += 5000;
  expect(stage.playback()).toEqual({ playing: false, speed: 0.5, seconds: held });
  stage.setTime(7);
  flushRaf();
  expect(state.times.at(-1)).toBe(7);
  expect(queued.size).toBe(0);

  // Resumed, time counts from the next frame, not from the pause.
  stage.setPlayback({ playing: true, speed: 1 });
  flushRaf();
  wall += 250;
  flushRaf();
  expect(stage.playback()!.seconds).toBeCloseTo(7.25, 9);

  // Wind on a held clock keeps frames coming and never moves the instant.
  stage.setPlayback({ playing: false });
  flushRaf();
  const sent = state.times.length;
  stage.setScene({ windStrength: 0.4 });
  for (let frame = 0; frame < 5; frame++) { wall += 100; expect(flushRaf()).toBe(1); }
  expect(state.times.length).toBe(sent);
  stage.setScene({ windStrength: 0 });
  flushRaf();
  expect(queued.size).toBe(0);
  expect([state.pairs, state.trees]).toEqual([1, 0]);

  // Back to one tree: the clock is the page's again.
  stage.setTree(OREGON_WHITE_OAK);
  expect(stage.playback()).toBeNull();
  stage.setPlayback({ playing: true });
  flushRaf();
  expect(queued.size).toBe(0);
  expect(state.times.length).toBe(sent);

  stage.setTime(3);
  stage.useAutomaticTime();
  expect([stage.playback(), state.automatic]).toEqual([null, 1]);
  stage.dispose();
  expect(hidden).toBeUndefined();
});

it("frames a pair as one subject, leaves a moved camera alone, and gives the single tree its camera back", async () => {
  const { canvas, wheel } = listeningCanvas();
  const stage = await createStage(canvas, { onError: (message) => { throw new Error(message); } });
  stage.setTree(OREGON_WHITE_OAK);
  stage.frame();
  wheel(2);
  const single = state.cameras.at(-1)!;
  expect(single.target).toEqual([0, 1, 0]);

  // A refused pair moves nothing.
  state.refusePair = true;
  expect(() => stage.setPair(TELPERION, LAURELIN)).toThrow("refused");
  expect(state.cameras.at(-1)).toBe(single);
  state.refusePair = false;

  stage.setPair(TELPERION, LAURELIN);
  const opening = state.cameras.at(-1)!;
  expect(opening.target).toEqual([4, 1, 0]);
  expect(opening.position[2]).toBeCloseTo(40, 9);

  // An opening pose nobody moved follows the canvas when it changes shape.
  let poses = state.cameras.length;
  state.onResize?.();
  expect(state.cameras.length).toBe(poses + 1);

  // The clock never moves the camera.
  poses = state.cameras.length;
  stage.setTime(7);
  stage.setPlayback({ playing: true, speed: 2 });
  for (let frame = 0; frame < 4; frame++) { wall += 100; flushRaf(); }
  expect(state.cameras.length).toBe(poses);

  // A hand's zoom is kept through a resize, until both are framed again.
  stage.zoom(-3);
  const moved = state.cameras.at(-1)!;
  expect(moved.position[2]).toBeLessThan(40);
  poses = state.cameras.length;
  state.onResize?.();
  expect(state.cameras.length).toBe(poses);
  stage.frame();
  expect(state.cameras.at(-1)!.position[2]).toBeCloseTo(40, 9);

  // A second pair keeps the single tree's camera for the way back.
  stage.zoom(1);
  stage.setPair(LAURELIN, TELPERION);
  stage.setTree(OREGON_WHITE_OAK);
  expect(state.cameras.at(-1)).toEqual(single);
  poses = state.cameras.length;
  state.onResize?.();
  expect(state.cameras.length).toBe(poses);

  // A timing session measures one tree: no pair goes up under it.
  const session = stage.timing();
  expect(() => stage.setPair(TELPERION, LAURELIN)).toThrow(/timing session/);
  expect(state.pairs).toBe(2);
  await session;
  stage.setPair(TELPERION, LAURELIN);
  expect(state.pairs).toBe(3);
  stage.dispose();
});

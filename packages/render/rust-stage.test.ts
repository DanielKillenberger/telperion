import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Pose, Renderer, SceneRow } from "./render";
import { LAURELIN, OREGON_WHITE_OAK, TELPERION } from "telperion/presets";

const state = vi.hoisted(() => ({
  carve: vi.fn(), clear: vi.fn(),
  freeze: vi.fn(), diagnostic: vi.fn(),
  figure: true, pairSavedFigure: null as boolean | null, setFigure: vi.fn(),
  contacts: vi.fn(), camera: vi.fn(), colliders: vi.fn(),
  field: vi.fn(), emitter: vi.fn(),
  wind: 0,
  touched: false,
  frames: 0,
  draws: 0,
  redrawRequested: 0,
  lastDrew: false,
  inFlight: false,
  preparing: false,
  failed: false,
  throwOnFrame: false,
  onResize: undefined as (() => void) | undefined,
  trees: 0,
  pairs: 0,
  paired: false,
  refusePair: false,
  refuseDraw: false,
  times: [] as number[],
  automatic: 0,
  cameras: [] as Pose[],
  redraw: false,
  previews: [] as unknown[],
  growths: 0,
}));

vi.mock("./render", () => ({
  createRenderer: async (_canvas: HTMLCanvasElement, onResize?: () => void): Promise<Renderer> => {
    state.onResize = onResize;
    return {
      setTree: () => {
        state.trees += 1;
        if (state.paired) {
          state.paired = false;
          state.figure = state.pairSavedFigure ?? true;
          state.pairSavedFigure = null;
        }
        return { foliageInstances: 1, floretInstances: 0, bounds: { min: [0, 0, 0], max: [1, 1, 1] }, height: 1 };
      },
      setTrunkCarving: state.carve,
      clearTrunkCarving: state.clear,
      trunkAt: height => ({ x: 1, z: 2, radius: height / 10 }),
      setPair: () => {
        if (state.refusePair) throw new Error("the second family was refused");
        state.pairs += 1;
        if (!state.paired) state.pairSavedFigure = state.figure;
        state.paired = true;
        state.figure = false;
        const tree = { foliageInstances: 1, floretInstances: 0, bounds: { min: [0, 0, 0], max: [1, 1, 1] }, height: 1 } as const;
        return { first: tree, second: tree };
      },
      setTime: (seconds: number) => {
        state.times.push(seconds);
        state.redraw = true;
      },
      useAutomaticTime: () => {
        state.automatic += 1;
      },
      setEnvironmentPreview: (preview) => { state.previews.push(preview); },
      worldRay: (x: number, y: number) => ({ origin: [x, y, 5], direction: [0, 0, -1] }),
      pickEnvironment: (x: number) => (x < 0 ? { id: "wall-1", part: "body", point: [x, 1, 0] } : null),
      beginGrowth: () => (state.growths += 1, {
        setObstacles: () => undefined,
        cut: () => ({ severed: 0, removedSegments: 0, removedCarbon: 0, removedReserve: 0 }),
        pickWood: () => null,
        committed: () => 1,
        horizon: () => 5,
        growTo: (age: number) => age,
        draw: () => {
          if (state.refuseDraw) throw new Error("the upload was refused");
          return { foliageInstances: 1, floretInstances: 0, bounds: { min: [0, 0, 0], max: [1, 1, 1] }, height: 1 };
        },
        dispose: () => undefined,
      }),
      setDiagnosticMode: state.diagnostic,
      setLodFrozen: state.freeze,
      setView: () => undefined,
      figure: () => (state.paired ? (state.pairSavedFigure ?? true) : state.figure),
      setFigure: (visible: boolean) => {
        state.setFigure(visible);
        if (state.paired) {
          state.pairSavedFigure = visible;
        } else {
          state.figure = visible;
        }
      },
      scene: () => ({ windStrength: state.wind }),
      setScene: (row: SceneRow) => {
        state.wind = row.windStrength ?? 0;
      },
      setWindField: state.field,
      addWindEmitter: state.emitter,
      setContacts: (contacts) => {
        state.contacts(contacts);
        state.touched = contacts.length > 0;
      },
      setColliders: (colliders) => {
        state.colliders(colliders);
      },
      colliderOverlayStats: () => ({ active: false, allocated: false, count: 0, allocations: 0, draws: 0 }),
      hero: () => state.paired
        ? { position: [4, 2, 40], target: [4, 1, 0] }
        : { position: [0, 2, 5], target: [0, 1, 0] },
      setCamera: (pose: Pose) => {
        state.camera(pose);
        state.cameras.push(pose);
      },
      requestRedraw: () => {
        state.redrawRequested += 1;
      },
      drewFrame: () => state.lastDrew,
      preparing: () => state.preparing,
      frame: () => {
        state.frames += 1;
        state.redraw = false;
        state.lastDrew = false;
        if (state.throwOnFrame) throw Error("surface lost");
        if (state.inFlight) {
          return true;
        }
        if (state.failed) {
          state.failed = false;
          return true;
        }
        state.draws += 1;
        state.lastDrew = true;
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
  vi.clearAllMocks();
  state.preparing = false;
  state.wind = 0;
  state.touched = false;
  state.frames = 0;
  state.draws = 0;
  state.redrawRequested = 0;
  state.lastDrew = false;
  state.inFlight = false;
  state.failed = false;
  state.throwOnFrame = false;
  state.onResize = undefined;
  state.trees = state.pairs = state.automatic = 0;
  state.paired = state.refusePair = state.refuseDraw = state.redraw = false;
  state.times = [];
  state.cameras = [];
  state.previews = [];
  state.growths = 0;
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

it("wakes the idle canvas for carving and clearing without moving the camera", async () => {
  const stage = await createStage(listeningCanvas().canvas, { onError: vi.fn() });
  stage.setTree(OREGON_WHITE_OAK);
  flushRaf();
  const camera = stage.orbit();
  const map = new Uint8Array(4);
  stage.setTrunkCarving(map, 1, 2, 3, 1.2, 0.75, 0.25);
  expect(state.carve).toHaveBeenCalledExactlyOnceWith(map, 1, 2, 3, 1.2, 0.75, 0.25);
  expect(flushRaf()).toBe(1);
  expect(stage.trunkAt(2)).toEqual({ x: 1, z: 2, radius: 0.2 });
  stage.clearTrunkCarving();
  expect(state.clear).toHaveBeenCalledOnce();
  expect(flushRaf()).toBe(1);
  expect(stage.orbit()).toBe(camera);
  stage.dispose();
});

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

  // A gust wakes a calm stage without touching ambient wind.
  stage.setWindField(false);
  expect(state.field).toHaveBeenCalledWith(false);
  expect(flushRaf()).toBe(1);
  stage.addWindEmitter(3, -2, 16, 2);
  expect(state.emitter).toHaveBeenCalledWith(3, -2, 16, 2);
  expect(flushRaf()).toBe(1);
  expect(state.wind).toBe(0);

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

it("says when a new picture waits for its programs, and when it is there", async () => {
  const { canvas } = listeningCanvas();
  const said: boolean[] = [];
  const stage = await createStage(canvas, { onError: (message) => { throw new Error(message); }, onPreparing: (yes) => said.push(yes) });
  flushRaf();
  expect(said).toEqual([]);
  state.preparing = state.inFlight = true;
  stage.setTree(OREGON_WHITE_OAK);
  flushRaf();
  flushRaf();
  expect(said).toEqual([true]);
  state.preparing = state.inFlight = false;
  flushRaf();
  expect(said).toEqual([true, false]);
  stage.dispose();
});

it("tells who waits for a picture when it is drawn, given up, failed or put away", async () => {
  const { canvas } = listeningCanvas();
  const said: boolean[] = [];
  const stage = await createStage(canvas, { onError: () => undefined, onPreparing: (yes) => said.push(yes) });
  const heard: string[] = [];
  const watch = (name: string, current = () => true) =>
    stage.shown(current).then(() => heard.push(name), (error) => heard.push(`${name}: ${error.message}`));
  const frame = async () => { flushRaf(); await new Promise((resolve) => setTimeout(resolve, 0)); };
  await frame();
  let wanted = true;
  state.preparing = state.inFlight = true;
  stage.setTree(OREGON_WHITE_OAK);
  void watch("drawn");
  void watch("given up", () => wanted);
  await frame();
  expect(heard).toEqual([]);
  wanted = false;
  await frame();
  expect(heard).toEqual(["given up"]);
  state.preparing = state.inFlight = false;
  await frame();
  expect(heard).toEqual(["given up", "drawn"]);

  state.preparing = state.inFlight = true;
  stage.setTree(OREGON_WHITE_OAK);
  await frame();
  void watch("failed");
  state.throwOnFrame = true;
  await frame();
  expect(heard.at(-1)).toBe("failed: surface lost");
  expect(said).toEqual([true, false, true, false]);
  void watch("put away");
  stage.dispose();
  await frame();
  expect(heard.at(-1)).toBe("put away: the stage was put away");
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

it("holds the zoom through rebuilds, growth and pruning views until Reframe", async () => {
  const { canvas, wheel } = listeningCanvas();
  const stage = await createStage(canvas, { onError: message => { throw Error(message); } });
  stage.setTree(OREGON_WHITE_OAK);
  stage.frameIfWaiting();
  expect(stage.orbit()).not.toBeNull();
  stage.frameNext();
  wheel(-2);
  expect(stage.waiting()).toBe(false);
  const branch = stage.orbit();
  stage.setTree({ ...OREGON_WHITE_OAK, age: 5 });
  stage.setView("bare");
  stage.beginGrowth(OREGON_WHITE_OAK).draw(2);
  stage.setView("whole");
  stage.frameIfWaiting();
  expect(stage.orbit()).toBe(branch);
  stage.frame();
  expect(stage.orbit()).not.toEqual(branch);
  stage.dispose();
});

it("keeps first-tree framing pending while inspecting a pair opened directly", async () => {
  const { canvas, wheel } = listeningCanvas();
  const stage = await createStage(canvas, { onError: message => { throw Error(message); } });
  stage.setPair(TELPERION, LAURELIN);
  wheel(-2);
  expect(stage.waiting()).toBe(true);
  stage.frame();
  stage.setTree(OREGON_WHITE_OAK);
  stage.frameIfWaiting();
  expect(stage.orbit()?.target).toEqual([0, 1, 0]);
  stage.dispose();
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
  // A tree grown through a scene has no `setTree`: its draw is the way back
  // too, and one the renderer refuses leaves the pair and its camera standing.
  stage.setPair(TELPERION, LAURELIN);
  const up = state.cameras.at(-1);
  state.refuseDraw = true;
  expect(() => stage.beginGrowth(OREGON_WHITE_OAK).draw(1)).toThrow("refused");
  expect(state.cameras.at(-1)).toBe(up);
  stage.zoom(-1);
  expect(state.cameras.at(-1)!.target).toEqual(up!.target);
  state.refuseDraw = false;
  stage.beginGrowth(OREGON_WHITE_OAK).draw(1);
  expect(state.cameras.at(-1)).toEqual(single);
  expect(stage.playback()).toBeNull();
  poses = state.cameras.length;
  state.onResize?.();
  expect(state.cameras.length).toBe(poses);

  // A timing session measures one tree: no pair goes up under it.
  const session = stage.timing();
  expect(() => stage.setPair(TELPERION, LAURELIN)).toThrow(/timing session/);
  expect(state.pairs).toBe(3);
  await session;
  stage.setPair(TELPERION, LAURELIN);
  expect(state.pairs).toBe(4);
  stage.dispose();
});

async function interactive() {
  vi.stubGlobal("window", new EventTarget());
  vi.stubGlobal("document", new EventTarget());
  const canvas = Object.assign(new EventTarget(), {
    width:800, height:600,
    getBoundingClientRect: () => ({ left:0, top:0, width:400, height:300 }),
    setPointerCapture: vi.fn(), hasPointerCapture: () => true, releasePointerCapture: vi.fn(),
  });
  const poke = { guide:vi.fn(), started:vi.fn() };
  const onError = vi.fn();
  const stage = await createStage(canvas as unknown as HTMLCanvasElement, { poke, onError });
  stage.setTree(OREGON_WHITE_OAK);
  stage.frame();
  stage.enablePush!(true);
  flushRaf();
  state.camera.mockClear();
  function send(type: string, patch = {}) {
    canvas.dispatchEvent(Object.assign(new Event(type), {
      pointerId:1, pointerType:"mouse", button:0, clientX:200, clientY:150, deltaY:53, ...patch,
    }));
  }
  return { stage, send, poke, onError, canvas };
}

it("coalesces a brush, latches Shift, and lets a calm preview and recovered tree sleep", async () => {
  const { stage, send, poke } = await interactive();
  send("pointermove");
  expect(poke.guide).toHaveBeenCalledWith(expect.objectContaining({ state:"preview" }));
  expect(flushRaf()).toBe(0);
  send("pointerdown");
  send("pointermove", { clientX:210 });
  send("pointermove", { clientX:230, shiftKey:true });
  send("wheel");
  flushRaf();
  flushRaf();
  expect(state.contacts).toHaveBeenCalledTimes(1);
  const contacts = state.contacts.mock.calls[0][0];
  expect(contacts.length).toBeGreaterThan(1);
  for (const contact of contacts) {
    expect(contact.push[0]).toBeCloseTo(8);
    expect(contact.radius).toBeCloseTo(.17);
  }
  expect(state.camera).not.toHaveBeenCalled();
  state.inFlight = true;
  send("pointerup", { clientX:550 });
  expect(state.contacts).toHaveBeenLastCalledWith([]);
  flushRaf();
  state.inFlight = false;
  expect(flushRaf()).toBe(1);
  expect(flushRaf()).toBe(0);
  send("pointerdown", { shiftKey:true });
  send("pointermove", { clientX:240, shiftKey:true });
  expect(state.camera.mock.calls[0][0].target[0]).toBeLessThan(0);
  send("pointermove", { clientX:260 });
  expect(state.camera.mock.calls[1][0].target).toEqual(state.camera.mock.calls[0][0].target);
  send("pointerup");
  send("wheel");
  expect(state.camera).toHaveBeenCalledTimes(3);
  expect(state.contacts).toHaveBeenCalledTimes(2);
  stage.dispose();
});

it("clears a held brush when switching to orbit, with no stale submission", async () => {
  const { stage, send, poke, canvas } = await interactive();
  send("pointerdown", { pointerType:"pen" });
  flushRaf();
  const first = state.contacts.mock.calls[0][0][0];
  expect(first.push[2]).toBeLessThan(0);
  canvas.getBoundingClientRect = () => ({ left:0, top:0, width:600, height:450 });
  state.onResize?.();
  expect(poke.guide.mock.lastCall?.[0].x).toBeCloseTo(300);
  send("pointermove", { clientX:235 });
  stage.enablePush!(false);
  expect(canvas.releasePointerCapture).toHaveBeenCalledWith(1);
  expect(poke.guide).toHaveBeenLastCalledWith(null);
  expect(state.contacts).toHaveBeenLastCalledWith([]);
  send("pointerup");
  send("pointerdown");
  send("pointermove", { clientX:260 });
  send("pointerup");
  flushRaf();
  expect(state.camera).toHaveBeenCalledTimes(1);
  expect(state.contacts).toHaveBeenCalledTimes(2);
  expect(flushRaf()).toBe(0);
  stage.dispose();
});

it.each(["pointerup", "pointercancel", "lostpointercapture"])("drops queued samples on %s", async type => {
  const { send, stage } = await interactive();
  send("pointerdown");
  send(type);
  flushRaf();
  expect(state.contacts).not.toHaveBeenCalled();
  stage.dispose();
});

it("waits for all fingers to lift after a second touch", async () => {
  const { send, stage } = await interactive();
  const touch = { pointerType:"touch" };
  send("pointerdown", touch);
  flushRaf();
  send("pointerdown", { ...touch, pointerId:2 });
  expect(state.touched).toBe(false);
  send("pointerup", { ...touch, pointerId:2 });
  send("pointermove", touch);
  flushRaf();
  expect(state.touched).toBe(false);
  send("pointerup", touch);
  send("pointerdown", touch);
  flushRaf();
  expect(state.touched).toBe(true);
  stage.dispose();
});

it.each(["blur","hidden","timing","tree","growth","leaf","dispose","pointercancel","lostpointercapture"])("clears the brush on %s", async action => {
  const { stage, send, poke } = await interactive();
  send("pointerdown");
  flushRaf();
  expect(state.touched).toBe(true);
  if (action === "pointercancel" || action === "lostpointercapture") send(action);
  if (action === "blur") window.dispatchEvent(new Event("blur"));
  if (action === "hidden") {
    Object.assign(document, { hidden:true });
    document.dispatchEvent(new Event("visibilitychange"));
  }
  if (action === "timing") await stage.timing();
  if (action === "tree") stage.setTree(OREGON_WHITE_OAK);
  if (action === "growth") stage.beginGrowth(OREGON_WHITE_OAK).draw(2);
  if (action === "leaf") stage.setView("leaf");
  if (action === "dispose") stage.dispose();
  flushRaf();
  expect(poke.guide).toHaveBeenLastCalledWith(null);
  expect(state.touched).toBe(false);
  stage.dispose();
});

it("removes an earlier contact and reports the binding message after rejection", async () => {
  const { stage, send, poke, onError } = await interactive();
  send("pointerdown");
  flushRaf();
  state.contacts.mockImplementationOnce(() => { throw Error("invalid push"); });
  send("pointermove", { clientX:225 });
  flushRaf();
  expect(onError).toHaveBeenCalledWith("Error: invalid push");
  expect(poke.guide).toHaveBeenLastCalledWith(null);
  expect(state.touched).toBe(false);
  stage.dispose();
});

it("reports invalid depth to the tool without poisoning the build", async () => {
  const { stage, send, poke, onError, canvas } = await interactive();
  canvas.width = 0;
  send("pointerdown");
  expect(poke.started).toHaveBeenCalledWith(true);
  expect(onError).not.toHaveBeenCalled();
  expect(state.touched).toBe(false);
  stage.dispose();
});

it("lets two fingers move the camera during timing and wheel zoom continue", async () => {
  const { stage, send } = await interactive();
  const timing = stage.timing();
  send("pointerdown", { pointerType:"touch" });
  send("pointerdown", { pointerType:"touch", pointerId:2 });
  send("pointermove", { pointerType:"touch", pointerId:2, clientX:250 });
  send("wheel");
  expect(state.camera).toHaveBeenCalledTimes(2);
  await timing;
  stage.dispose();
});

it("lets a pressed branch go when a second tree arrives, and drags the pair's camera where it pressed one tree", async () => {
  const { stage, send, poke } = await interactive();
  send("pointerdown");
  flushRaf();
  expect(state.contacts.mock.lastCall![0].length).toBeGreaterThan(0);
  stage.setPair(TELPERION, LAURELIN);
  expect(state.contacts).toHaveBeenLastCalledWith([]);
  send("pointerup");
  flushRaf();
  for (const spy of [state.contacts, state.camera, poke.guide]) spy.mockClear();
  // Beside a second tree the same drag walks round both and presses neither.
  send("pointermove");
  send("pointerdown");
  send("pointermove", { clientX:240 });
  send("pointerup");
  flushRaf();
  expect(poke.guide).not.toHaveBeenCalled();
  expect(state.contacts).not.toHaveBeenCalled();
  expect(state.camera).toHaveBeenCalledTimes(1);
  // One tree again: the camera it had, and the brush it had.
  stage.setTree(OREGON_WHITE_OAK);
  expect(state.camera.mock.lastCall![0]).toEqual({ position: [0, 2, 5], target: [0, 1, 0] });
  send("pointerdown");
  flushRaf();
  expect(state.contacts.mock.lastCall![0].length).toBeGreaterThan(0);
  stage.dispose();
});

it("rejects a single tree's pending capture when a pair replaces it", async () => {
  const canvas = {
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  } as unknown as HTMLCanvasElement;
  const stage = await createStage(canvas, { onError: () => undefined });
  flushRaf();
  state.inFlight = true;
  const read = vi.fn(() => "single");
  const shot = stage.capture(read);
  flushRaf();
  stage.setPair(TELPERION, LAURELIN);
  state.inFlight = false;
  flushRaf();
  await expect(shot).rejects.toThrow("capture-unavailable");
  expect(read).not.toHaveBeenCalled();
  stage.dispose();
});

it("captures synchronously right after frame() draws, waits out in-flight frames, and rejects on dispose or error", async () => {
  const canvas = {
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  } as unknown as HTMLCanvasElement;
  const errors: string[] = [];
  const stage = await createStage(canvas, { onError: msg => errors.push(msg) });
  // Settle initial mount frame.
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(0);

  // Idle canvas: capture forces a redraw and runs `read` inside tick() right after draw.
  let observedDraws = 0;
  const idleShot = stage.capture(el => {
    expect(el).toBe(canvas);
    observedDraws = state.draws;
    return "idle-ok";
  });
  expect(state.redrawRequested).toBe(1);
  expect(queued.size).toBe(1);
  expect(flushRaf()).toBe(1);
  expect(await idleShot).toBe("idle-ok");
  expect(observedDraws).toBe(2);

  // In-flight frame: capture waits until a frame actually draws.
  state.inFlight = true;
  let readCalls = 0;
  const waitingShot = stage.capture(() => {
    readCalls += 1;
    return "after-flight";
  });
  expect(flushRaf()).toBe(1);
  expect(readCalls).toBe(0);
  expect(queued.size).toBe(1);
  state.inFlight = false;
  expect(flushRaf()).toBe(1);
  expect(await waitingShot).toBe("after-flight");
  expect(readCalls).toBe(1);

  // Frame error rejects pending captures cleanly.
  state.throwOnFrame = true;
  const brokenShot = stage.capture(() => "never");
  expect(flushRaf()).toBe(1);
  await expect(brokenShot).rejects.toThrow("surface lost");
  expect(errors).toHaveLength(1);
  state.throwOnFrame = false;

  // Disposal rejects queued and subsequent captures with capture-unavailable.
  const pendingOnDispose = stage.capture(() => "gone");
  stage.dispose();
  await expect(pendingOnDispose).rejects.toThrow("capture-unavailable");
  await expect(stage.capture(() => "after-dispose")).rejects.toThrow("capture-unavailable");
});

/* studio-environment-and-pruning R8, R10: while a tool is set a plain
   press is its own, by the canvas's own box; a drag restates the preview
   and builds nothing; a second finger or a lost window ends it uncommitted. */

function tooled() {
  const calls: string[] = [];
  const tool = {
    take: true,
    down: (at: { clientX: number }) => { calls.push(`down ${at.clientX}`); return tool.take; },
    move: (at: { clientX: number }, pressed: boolean) => { calls.push(`${pressed ? "drag" : "hover"} ${at.clientX}`); },
    up: () => { calls.push("up"); },
    cancel: () => { calls.push("cancel"); },
  };
  return { tool, calls };
}

it("hands a plain press to the tool, a drag of it to no build, and a press it leaves to the camera", async () => {
  const { stage, send } = await interactive();
  stage.enablePush!(false);
  const { tool, calls } = tooled();
  stage.setTool(tool);
  // The canvas is 400 by 300 CSS pixels whatever its backing store: the centre is the middle of the picture.
  expect(stage.ray({ clientX: 200, clientY: 150, pointerType: "mouse" }).origin).toEqual([0, 0, 5]);
  expect(stage.ray({ clientX: 400, clientY: 0, pointerType: "mouse" }).origin).toEqual([1, 1, 5]);
  expect(stage.pickEnvironment({ clientX: 100, clientY: 150, pointerType: "mouse" })).toMatchObject({ id: "wall-1" });
  expect(stage.pickEnvironment({ clientX: 300, clientY: 150, pointerType: "mouse" })).toBeNull();
  send("pointermove", { clientX: 10 });
  send("pointerdown", { clientX: 20 });
  const [trees, growths] = [state.trees, state.growths];
  for (let x = 21; x <= 60; x += 1) {
    send("pointermove", { clientX: x });
    stage.setEnvironmentPreview({ obstacles: [], cuts: [] });
  }
  flushRaf();
  send("pointerup", { clientX: 60 });
  expect(calls.slice(0, 3)).toEqual(["hover 10", "down 20", "drag 21"]);
  expect(calls.at(-1)).toBe("up");
  expect(calls.filter((call) => call === "up")).toHaveLength(1);
  // Forty previews, and neither a tree nor a growth was built; the camera stood still.
  expect(state.previews).toHaveLength(40);
  expect([state.trees, state.growths]).toEqual([trees, growths]);
  expect(state.camera).not.toHaveBeenCalled();
  // Shift pans and a press the tool leaves orbits: both are the camera's.
  tool.take = false;
  send("pointerdown", { clientX: 100 });
  send("pointermove", { clientX: 140 });
  send("pointerup", { clientX: 140 });
  flushRaf();
  expect(state.camera).toHaveBeenCalled();
  expect(calls.at(-1)).toBe("down 100");
  stage.dispose();
});

it.each(["second finger", "blur", "pointercancel", "another tool"])("ends a tool's gesture uncommitted on %s", async (action) => {
  const { stage, send } = await interactive();
  stage.enablePush!(false);
  const { tool, calls } = tooled();
  stage.setTool(tool);
  const touch = { pointerType: "touch" };
  send("pointerdown", action === "second finger" ? touch : {});
  if (action === "second finger") send("pointerdown", { ...touch, pointerId: 2 });
  if (action === "blur") window.dispatchEvent(new Event("blur"));
  if (action === "pointercancel") send("pointercancel");
  if (action === "another tool") stage.setTool(null);
  expect(calls).toEqual(["down 200", "cancel"]);
  send("pointerup", action === "second finger" ? touch : {});
  expect(calls).not.toContain("up");
  stage.dispose();
});

/* studio-environment-and-pruning, Phone: two fingers are the camera's
   whatever one finger was doing, so a phone can zoom and slide the tree
   while a tool, the brush or neither holds a plain press. */
it.each(["tool", "brush", "camera"])("zooms and slides with two fingers over a %s press", async (holding) => {
  const { stage, send } = await interactive();
  stage.enablePush!(holding === "brush");
  const { tool, calls } = tooled();
  if (holding === "tool") stage.setTool(tool);
  const far = () => {
    const { position, target } = state.cameras.at(-1)!;
    return Math.hypot(position[0] - target[0], position[1] - target[1], position[2] - target[2]);
  };
  stage.zoom(0);
  const start = far();
  const touch = { pointerType: "touch" };
  // One finger presses and drags; the second lands beside where it now is.
  send("pointerdown", { ...touch, clientX: 110 });
  send("pointermove", { ...touch, clientX: 150 });
  const begun = holding === "camera" ? far() : start;
  send("pointerdown", { ...touch, pointerId: 2, clientX: 250 });
  if (holding === "tool") expect(calls).toEqual(["down 110", "drag 150", "cancel"]);
  // Fingers 100 px apart spread to 200: twice as near.
  send("pointermove", { ...touch, clientX: 100 });
  send("pointermove", { ...touch, pointerId: 2, clientX: 300 });
  expect(begun).toBeCloseTo(start, 9);
  expect(far()).toBeCloseTo(start / 2, 9);
  const aimed = state.cameras.at(-1)!.target;
  // Both carried 40 px to the right at that spread: the subject follows, no nearer.
  send("pointermove", { ...touch, clientX: 140 });
  send("pointermove", { ...touch, pointerId: 2, clientX: 340 });
  expect(far()).toBeCloseTo(start / 2, 9);
  expect(state.cameras.at(-1)!.target[0]).toBeLessThan(aimed[0]);
  // One finger left behind moves nothing, and commits nothing.
  send("pointerup", { ...touch, pointerId: 2 });
  const poses = state.cameras.length;
  send("pointermove", { ...touch, clientX: 10 });
  send("pointerup", touch);
  expect(state.cameras.length).toBe(poses);
  expect(calls).not.toContain("up");
  expect(state.touched).toBe(false);
  stage.dispose();
});

it("forwards collider overlay updates, schedules one redraw, and clears colliders when entering pair mode", async () => {
  const canvas = {
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  } as unknown as HTMLCanvasElement;
  const stage = await createStage(canvas, { onError: () => undefined });
  expect(flushRaf()).toBe(1);
  expect(queued.size).toBe(0);

  const payload = {
    geometry: new Float32Array([0, 0, 0, 0, 2, 0, 0.2]),
    runs: new Uint32Array([0]),
  };
  stage.setColliders?.(payload);
  expect(state.colliders).toHaveBeenLastCalledWith(payload);
  expect(queued.size).toBe(1);
  expect(flushRaf()).toBe(1);
  // Calm canvas stays idle with zero ongoing animation callbacks.
  expect(queued.size).toBe(0);

  stage.setPair(TELPERION, LAURELIN);
  expect(state.colliders).toHaveBeenLastCalledWith(null);

  stage.setColliders?.(null);
  expect(state.colliders).toHaveBeenLastCalledWith(null);
  expect(stage.colliderOverlayStats?.()).toEqual({ active: false, allocated: false, count: 0, allocations: 0, draws: 0 });
  stage.dispose();
});

it("redraws a calm tree when LOD or shading changes without reframing", async () => {
  const stage = await createStage(listeningCanvas().canvas, { onError: () => undefined });
  flushRaf();
  state.camera.mockClear();
  stage.setLodFrozen(true);
  expect(flushRaf()).toBe(1);
  stage.setDiagnosticMode("wind-activity");
  expect(flushRaf()).toBe(1);
  expect(state.freeze).toHaveBeenCalledWith(true);
  expect(state.diagnostic).toHaveBeenCalledWith("wind-activity");
  expect(state.camera).not.toHaveBeenCalled();
  stage.dispose();
});

it("restores the single-tree scale figure after pair mode interrupts a pending capture (S7)", async () => {
  state.figure = true;
  state.pairSavedFigure = null;
  const stage = await createStage(listeningCanvas().canvas, { onError: () => undefined });
  flushRaf();
  stage.setTree(OREGON_WHITE_OAK);
  expect(stage.figure()).toBe(true);

  // Thumbnail capture hides figure and schedules a capture frame.
  const saved = stage.figure();
  stage.setFigure(false);
  expect(stage.figure()).toBe(false);
  const pending = stage.capture(() => "frame");

  // Pair mode activates while capture is pending: snapshots figure=false, rejects capture.
  stage.setPair(TELPERION, LAURELIN);
  await expect(pending).rejects.toThrow("capture-unavailable");
  expect(state.figure).toBe(false);

  // Capture finally block restores figure while pair mode is active: updates saved single-tree
  // preference without showing a figure beside the pair.
  stage.setFigure(saved);
  expect(state.figure).toBe(false);
  expect(stage.figure()).toBe(true);

  // Leaving pair mode restores the single tree's figure to true.
  stage.setTree(OREGON_WHITE_OAK);
  expect(state.figure).toBe(true);
  expect(stage.figure()).toBe(true);
  stage.dispose();
});

it("frames the tree in the part the controls leave, glides to a new one, and keeps the hand's own orbit", async () => {
  const { canvas } = listeningCanvas();
  Object.assign(canvas, { clientWidth: 390, clientHeight: 844 });
  const stage = await createStage(canvas, { onError: () => undefined });
  expect(stage.setFree({ top: 60, right: 0, bottom: 130, left: 0 })).toBeNull();
  stage.setTree(OREGON_WHITE_OAK);
  stage.frame();
  const hand = stage.orbit()!;
  const resting = state.cameras.at(-1)!;
  // The bottom bar is the deeper of the two: the eye looks below the tree, which stands above the middle.
  expect(hand.target).toEqual([0, 1, 0]);
  expect(resting.target[1]).toBeLessThan(1);
  while (flushRaf()) wall += 16;

  // A sheet opens: nothing jumps, each frame moves on, and it comes to rest.
  stage.setFree({ top: 60, right: 0, bottom: 400, left: 0 });
  expect(state.cameras.at(-1)).toEqual(resting);
  const before = state.cameras.length;
  while (flushRaf()) wall += 16;
  const glided = state.cameras.slice(before).map(pose => pose.target[1]);
  expect(glided.length).toBeGreaterThan(15);
  glided.slice(1).forEach((y, i) => expect(y).toBeLessThanOrEqual(glided[i]));
  expect(queued.size).toBe(0);
  expect(stage.orbit()).toBe(hand);

  // It closes, and the first picture is back.
  stage.setFree({ top: 60, right: 0, bottom: 130, left: 0 });
  while (flushRaf()) wall += 16;
  state.cameras.at(-1)!.target.forEach((value, i) => expect(value).toBeCloseTo(resting.target[i], 10));

  // Asked not to glide, it is there at once; said to be uncovered, it is the hand's orbit.
  stage.setFree(null);
  expect(state.cameras.at(-1)!.target).toEqual(hand.target);
  stage.dispose();
});

it("gives the single tree its own frame back after a pair", async () => {
  const { canvas } = listeningCanvas();
  Object.assign(canvas, { clientWidth: 390, clientHeight: 844 });
  const stage = await createStage(canvas, { onError: () => undefined });
  stage.setFree({ top: 60, right: 0, bottom: 130, left: 0 });
  stage.setTree(OREGON_WHITE_OAK);
  stage.frame();
  const single = state.cameras.at(-1)!;
  stage.setPair(TELPERION, LAURELIN);
  expect(state.cameras.at(-1)).not.toEqual(single);
  stage.setTree(OREGON_WHITE_OAK);
  expect(state.cameras.at(-1)).toEqual(single);
  stage.dispose();
});

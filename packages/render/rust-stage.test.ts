import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Renderer, SceneRow } from "./render";
import { OREGON_WHITE_OAK } from "telperion/presets";

const state = vi.hoisted(() => ({
  contacts: vi.fn(), camera: vi.fn(),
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
        state.contacts(contacts);
        state.touched = contacts.length > 0;
      },
      hero: () => ({ position: [0, 2, 5], target: [0, 1, 0] }),
      setCamera: state.camera,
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
  vi.clearAllMocks();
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

const settings = { enabled:true, pin:false, radiusFraction:.1, strength:1 };
async function interactive(pin = false) {
  vi.stubGlobal("window", new EventTarget());
  vi.stubGlobal("document", new EventTarget());
  const canvas = Object.assign(new EventTarget(), {
    width:800, height:600,
    getBoundingClientRect: () => ({ left:0, top:0, width:400, height:300 }),
    setPointerCapture: vi.fn(), hasPointerCapture: () => true, releasePointerCapture: vi.fn(),
  });
  const poke = { guide:vi.fn(), started:vi.fn(), pinned:vi.fn() };
  const onError = vi.fn();
  const stage = await createStage(canvas as unknown as HTMLCanvasElement, { poke, onError });
  stage.setTree(OREGON_WHITE_OAK);
  stage.frame();
  stage.poke!.configure({ ...settings, pin });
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
  expect(state.contacts.mock.calls[0][0][0].push[0]).toBeCloseTo(1);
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

it("keeps a pin fixed through orbit, zoom, resize and reframe, editing only its force and radius", async () => {
  const { stage, send, poke, canvas } = await interactive(true);
  send("pointerdown");
  send("pointerup");
  flushRaf();
  const first = state.contacts.mock.calls[0][0][0];
  expect(Math.hypot(...first.push)).toBeCloseTo(1);
  expect(poke.pinned).toHaveBeenCalledWith(true);
  send("pointerdown");
  send("pointermove", { clientX:260 });
  send("pointerup");
  send("wheel");
  stage.frame();
  canvas.getBoundingClientRect = () => ({ left:0, top:0, width:600, height:450 });
  state.onResize?.();
  expect(poke.guide.mock.lastCall?.[0].x).toBeCloseTo(300);
  flushRaf();
  expect(state.camera).toHaveBeenCalledTimes(3);
  expect(state.contacts).toHaveBeenCalledTimes(1);
  stage.poke!.configure({ ...settings, enabled:false, radiusFraction:.2, strength:3 });
  flushRaf();
  const edited = state.contacts.mock.lastCall?.[0][0];
  expect(edited.centre).toEqual(first.centre);
  expect(edited.radius).toBe(.2);
  expect(Math.hypot(...edited.push)).toBeCloseTo(3);
  stage.poke!.release();
  expect(state.touched).toBe(false);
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

it.each(["blur","hidden","timing","tree","growth","leaf","dispose"])("clears pins on %s", async action => {
  const { stage, send, poke } = await interactive(true);
  send("pointerdown");
  send("pointerup");
  flushRaf();
  expect(state.touched).toBe(true);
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

it("allows a second finger to orbit during timing and wheel zoom to continue", async () => {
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

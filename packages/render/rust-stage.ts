import { brush, brushRadius, lens, type Guide, type Stroke } from "./limb-poke";
export type { Guide } from "./limb-poke";
import {
  createRenderer,
  type Contact,
  type FrameStats,
  type Growth,
  type Renderer,
  type SceneRow,
  type Submitted,
  type TimingReport,
  type View,
} from "./render";
import type { Family } from "telperion/presets";

import { eyeOf, orbitOf, pan, push, turn, type Orbit } from "./orbit";

/* ------------------------------------------------------------------ *
 * THE CLAY ROOM, ON THE RUST RENDERER
 *
 * The same contract the three.js stage had, over a canvas the Rust
 * renderer draws: hand it a tree, tell it which view, and it keeps
 * drawing. The panel owns the dials and this owns everything about
 * the picture - the frame loop, the pointer, and when the camera is
 * allowed to move.
 *
 * The camera rule is the old room's, unchanged, and it is the one
 * thing here worth stating twice: the camera moves when it is asked
 * to and at no other time. A camera that re-frames whenever the tree
 * changes size follows the height dial around the room while it is
 * being dragged, which reads as the room moving rather than the tree
 * growing. So the latch lives here rather than in the component: the
 * component outlives its own stage, and a latch held there would be
 * spent on a stage that no longer exists.
 * ------------------------------------------------------------------ */

export interface Stage {
  enablePush?(enabled: boolean): void;
  /** Replaces the tree with the one these parameters describe, grown on
   *  the CPU (`Renderer.setTree`). Throws the generator's or the
   *  renderer's own message; the tree already on the canvas stays where
   *  it is. */
  setTree(family: Family): Submitted;
  /** The family's tree before its first year, growing on the CPU
   *  (`Renderer.beginGrowth`); the tree on the canvas stays. */
  beginGrowth(family: Family): Growth;
  setView(view: View): void;
  /** The sun, sky and ground the renderer is drawing under, its own default
   *  until something sets another. */
  scene(): SceneRow;
  /** Stands the sun somewhere else. Throws the renderer's own message for a
   *  row it will not have; the sky on the canvas stays where it was. */
  setScene(row: SceneRow): void;
  /** Replaces the spheres pressing on the tree (`Renderer.setContacts`);
   *  the frame loop runs until the limbs they moved have settled. */
  setContacts(contacts: readonly Contact[]): void;
  /** Frames the tree that is on the canvas now. */
  frame(): void;
  /** Where the camera stands, or null before the first tree is framed. */
  orbit(): Orbit | null;
  /** Stands the camera at this orbit, as a drag or the wheel would. */
  look(orbit: Orbit): void;
  /** Frames it only while this stage is still waiting to be framed - on
   *  its first tree, or on the next one after `frameNext`. */
  frameIfWaiting(): void;
  /** Whether the stage is still waiting to be framed. */
  waiting(): boolean;
  /** Asks for the next tree to arrive to be framed, for a caller that
   *  has just requested one and cannot frame it yet. */
  frameNext(): void;
  /** Forces a fresh frame and synchronously invokes `read(canvas)` right after
   *  `renderer.frame()` draws into the WebGPU swapchain, before compositor
   *  presentation clears it. Rejects with `capture-unavailable` on disposal,
   *  during a timing session, or if drawing fails. */
  capture<T>(read: (canvas: HTMLCanvasElement) => T): Promise<T>;
  /** What the renderer drew on its last frame. */
  stats(): FrameStats;
  /** Runs the GPU timing session. The frame loop stands aside for it, so
   *  what is measured is the session's own frames and nothing else. */
  timing(): Promise<TimingReport>;
  dispose(): void;
}

export interface StageOptions {
  poke?: { guide(value: Guide | null): void; started(needsFrame: boolean): void };
  /** Reports contact rejections and frame failures. A failed frame stops the loop. */
  onError(message: string): void;
}

/** How many notches one wheel event is worth. Browsers report pixels,
 *  lines or pages depending on the device; a notch is about a line. */
const WHEEL_NOTCH = 53;

export async function createStage(
  canvas: HTMLCanvasElement,
  options: StageOptions,
): Promise<Stage> {
  let orbit: Orbit | null = null;
  let waitingToFrame = true;
  let measuring = false;
  let disposed = false;
  let handle: number | null = null;
  let renderer!: Renderer;
  interface PendingCapture {
    read: (canvas: HTMLCanvasElement) => unknown;
    resolve: (value: unknown) => void;
    reject: (reason: unknown) => void;
  }
  const captures: PendingCapture[] = [];
  const failCaptures = (error: unknown): void => {
    for (const pending of captures.splice(0)) pending.reject(error);
  };

  /* Event-driven frame scheduling (fn-388): draw on demand when anything
     changes, and only keep requestAnimationFrame running while the renderer
     reports another frame is due (active wind or a pending redraw). An idle
     calm canvas schedules zero animation callbacks. */
  const tick = (): void => {
    handle = null;
    if (disposed || measuring) {
      failCaptures(Error("capture-unavailable"));
      return;
    }
    let keepGoing = false;
    try {
      flush();
      keepGoing = renderer.frame();
    } catch (error) {
      failCaptures(error);
      options.onError(String(error));
      return;
    }
    if (captures.length > 0) {
      if (renderer.drewFrame()) {
        for (const pending of captures.splice(0)) {
          try {
            pending.resolve(pending.read(canvas));
          } catch (error) {
            pending.reject(error);
          }
        }
      } else if (!keepGoing) {
        failCaptures(Error("capture-unavailable"));
      }
    }
    if (keepGoing) schedule();
  };
  const schedule = (): void => {
    if (disposed || measuring || handle !== null) return;
    handle = requestAnimationFrame(tick);
  };

  renderer = await createRenderer(canvas, () => { guide(); schedule(); });

  const look = (next: Orbit): void => {
    orbit = next;
    renderer.setCamera({ position: eyeOf(next), target: next.target });
    if (!drag) release();
    guide();
    schedule();
  };

  const frame = (): void => {
    const pose = renderer.hero();
    if (pose === null) return;
    waitingToFrame = false;
    look(orbitOf(pose.position, pose.target));
  };

  schedule();

  const setContacts = (contacts: readonly Contact[]): void => {
    renderer.setContacts(contacts);
    schedule();
  };

  let bounds: Submitted["bounds"] | undefined;
  let enabled = false;
  let stroke: Stroke | undefined;
  let pending = false;
  let submitted = false;
  let leaf = false;
  let drag: { id: number; kind: "push" | "camera"; x: number; y: number } | null = null;
  const touches = new Set<number>();
  let multi = false;
  const camera = () => orbit && lens(orbit, canvas.getBoundingClientRect(), canvas.width / canvas.height);
  const guide = () => {
    if (!stroke || !bounds) return;
    const state = drag?.kind === "push" ? "pressing" : "preview";
    options.poke?.guide(camera()?.project(stroke, brushRadius(bounds), state) ?? null);
  };
  const endDrag = () => {
    const id = drag?.id;
    drag = null;
    if (id !== undefined && canvas.hasPointerCapture(id)) canvas.releasePointerCapture(id);
  };
  const release = () => {
    if (drag?.kind === "push") endDrag();
    pending = false;
    if (stroke) options.poke?.guide(null);
    stroke = undefined;
    if (submitted) {
      submitted = false;
      try { setContacts([]); } catch (error) { options.onError(String(error)); }
    }
  };
  const flush = () => {
    if (!pending || !stroke || !bounds) return;
    pending = false;
    try {
      setContacts(brush(stroke, bounds));
      submitted = true;
    } catch (error) {
      release();
      options.onError(String(error));
    }
  };
  const replace = (tree: Submitted) => {
    release();
    bounds = tree.bounds;
    schedule();
    return tree;
  };
  const sample = (event: PointerEvent, pressing: boolean) => {
    const next = bounds && camera()?.stroke(event, bounds, stroke);
    if (pressing && (!stroke || !next)) options.poke?.started(!next);
    if (!next) {
      release();
      return;
    }
    if (next === stroke) return;
    stroke = next;
    guide();
    if (pressing) {
      pending = true;
      schedule();
    }
  };
  const armed = () => enabled && !leaf && !measuring;
  const onPointerDown = (event: PointerEvent): void => {
    if (orbit === null) return;
    if (event.pointerType === "touch") {
      touches.add(event.pointerId);
      canvas.setPointerCapture(event.pointerId);
      if ((touches.size > 1 && drag?.kind === "push") || multi) {
        multi = true;
        // Both fingers stay captured until their own up/cancel, even outside.
        drag = null;
        release();
        return;
      }
    }
    if (drag?.kind === "push" || multi) return;
    const kind = !drag && !event.shiftKey && armed() && event.button === 0 ? "push" : "camera";
    release();
    drag = { id: event.pointerId, kind, x: event.clientX, y: event.clientY };
    if (event.pointerType !== "touch") canvas.setPointerCapture(event.pointerId);
    if (kind === "push") sample(event, true);
  };
  const onPointerMove = (event: PointerEvent): void => {
    if (multi || orbit === null) return;
    if (!drag) {
      if (armed() && event.pointerType !== "touch" && !event.buttons) sample(event, false);
      return;
    }
    if (drag.id !== event.pointerId) return;
    if (drag.kind === "push") return sample(event, true);
    const move = event.shiftKey ? pan : turn;
    look(move(orbit, event.clientX - drag.x, event.clientY - drag.y));
    drag.x = event.clientX;
    drag.y = event.clientY;
  };
  const onPointerUp = (event: PointerEvent): void => {
    touches.delete(event.pointerId);
    if (!touches.size) multi = false;
    if (drag?.id !== event.pointerId) return;
    if (drag.kind === "push") release();
    else endDrag();
  };
  const leave = () => { if (!drag) release(); };
  const reset = () => {
    touches.clear();
    multi = false;
    endDrag();
    release();
  };
  const visibility = () => { if (document.hidden) reset(); };
  const onWheel = (event: WheelEvent): void => {
    if (orbit === null) return;
    event.preventDefault();
    if (drag?.kind === "push") return;
    look(push(orbit, event.deltaY / WHEEL_NOTCH));
  };

  canvas.addEventListener("pointerdown", onPointerDown);
  canvas.addEventListener("pointermove", onPointerMove);
  canvas.addEventListener("pointerup", onPointerUp);
  canvas.addEventListener("pointercancel", onPointerUp);
  canvas.addEventListener("lostpointercapture", onPointerUp);
  canvas.addEventListener("pointerleave", leave);
  if (options.poke) {
    window.addEventListener("blur", reset);
    document.addEventListener("visibilitychange", visibility);
  }
  canvas.addEventListener("wheel", onWheel, { passive: false });

  return {
    enablePush: options.poke && ((value) => {
      enabled = value;
      if (!enabled) release();
    }),
    setTree: (family) => replace(renderer.setTree(family)),
    beginGrowth: (family) => {
      release();
      const growth = renderer.beginGrowth(family);
      return {
        committed: () => growth.committed(),
        horizon: () => growth.horizon(),
        growTo: (age) => growth.growTo(age),
        draw: (at) => replace(growth.draw(at)),
        drawUnfolding: (at) => replace(growth.drawUnfolding ? growth.drawUnfolding(at) : growth.draw(at)),
        dispose: () => growth.dispose(),
      };
    },
    scene: () => renderer.scene(),
    setScene: (row) => {
      renderer.setScene(row);
      schedule();
    },
    setContacts,
    setView: (view) => {
      renderer.setView(view);
      leaf = view === "leaf";
      if (leaf) release();
      // A view is a different subject - one leaf at generated scale is
      // centimetres where the tree was metres - so it is framed rather
      // than looked at from where the whole tree was.
      frame();
      schedule();
    },
    frame,
    orbit: () => orbit,
    look,
    frameIfWaiting: () => {
      if (waitingToFrame) frame();
    },
    waiting: () => waitingToFrame,
    frameNext: () => {
      waitingToFrame = true;
    },
    capture: <T>(read: (canvas: HTMLCanvasElement) => T) => {
      if (disposed || measuring) return Promise.reject(Error("capture-unavailable"));
      return new Promise<T>((resolve, reject) => {
        captures.push({
          read,
          resolve: resolve as (value: unknown) => void,
          reject,
        });
        try {
          renderer.requestRedraw();
          schedule();
        } catch (error) {
          failCaptures(error);
        }
      });
    },
    stats: () => renderer.stats(),
    timing: async () => {
      release();
      measuring = true;
      failCaptures(Error("capture-unavailable"));
      if (handle !== null) {
        cancelAnimationFrame(handle);
        handle = null;
      }
      try {
        return await renderer.timing();
      } finally {
        measuring = false;
        schedule();
      }
    },
    dispose: () => {
      if (disposed) return;
      disposed = true;
      failCaptures(Error("capture-unavailable"));
      if (handle !== null) {
        cancelAnimationFrame(handle);
        handle = null;
      }
      canvas.removeEventListener("pointerdown", onPointerDown);
      canvas.removeEventListener("pointermove", onPointerMove);
      canvas.removeEventListener("pointerup", onPointerUp);
      canvas.removeEventListener("pointercancel", onPointerUp);
      canvas.removeEventListener("wheel", onWheel);
      canvas.removeEventListener("lostpointercapture", onPointerUp);
      canvas.removeEventListener("pointerleave", leave);
      if (options.poke) {
        window.removeEventListener("blur", reset);
        document.removeEventListener("visibilitychange", visibility);
      }
      reset();
      renderer.dispose();
    },
  };
}

import { extent, lens, scale, type Guide, type PokeSettings, type Stroke } from "./limb-poke";
export type { Guide, PokeSettings } from "./limb-poke";
export { extent } from "./limb-poke";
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
  poke?: { configure(settings: PokeSettings): void; release(): void };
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
  /** Frames it only while this stage is still waiting to be framed - on
   *  its first tree, or on the next one after `frameNext`. */
  frameIfWaiting(): void;
  /** Whether the stage is still waiting to be framed. */
  waiting(): boolean;
  /** Asks for the next tree to arrive to be framed, for a caller that
   *  has just requested one and cannot frame it yet. */
  frameNext(): void;
  /** What the renderer drew on its last frame. */
  stats(): FrameStats;
  /** Runs the GPU timing session. The frame loop stands aside for it, so
   *  what is measured is the session's own frames and nothing else. */
  timing(): Promise<TimingReport>;
  dispose(): void;
}

export interface StageOptions {
  poke?: { guide(value: Guide | null): void; pinned(value: boolean): void; started(): void };
  /** Where a failure inside the frame loop goes. The loop stops on one:
   *  a renderer that cannot draw will not draw sixty times a second. */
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

  /* Event-driven frame scheduling (fn-388): draw on demand when anything
     changes, and only keep requestAnimationFrame running while the renderer
     reports another frame is due (active wind or a pending redraw). An idle
     calm canvas schedules zero animation callbacks. */
  const tick = (): void => {
    handle = null;
    if (disposed || measuring) return;
    try {
      flush();
      if (renderer.frame()) schedule();
    } catch (error) {
      options.onError(String(error));
    }
  };
  const schedule = (): void => {
    if (disposed || measuring || handle !== null) return;
    handle = requestAnimationFrame(tick);
  };

  renderer = await createRenderer(canvas, () => { guide(); schedule(); });

  const look = (next: Orbit): void => {
    orbit = next;
    renderer.setCamera({ position: eyeOf(next), target: next.target });
    if (!pinned && !drag) release();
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
  let settings: PokeSettings | undefined;
  let sphere: Stroke | undefined;
  let pinned = false;
  let pending = false;
  let submitted = false;
  let leaf = false;
  let drag: { id: number; kind: "push" | "pan" | "turn"; x: number; y: number } | null = null;
  const touches = new Set<number>();
  let multi = false;
  const camera = () => orbit && lens(orbit, canvas.getBoundingClientRect(), canvas.width / canvas.height);
  const radius = () => bounds && settings ? extent(bounds) * settings.radiusFraction : 0;
  const guide = () => {
    if (!sphere) return;
    const state = pinned ? "pinned" : drag?.kind === "push" ? "pressing" : "preview";
    options.poke?.guide(camera()?.project(sphere, radius(), state) ?? null);
  };
  const endDrag = () => {
    const id = drag?.id;
    drag = null;
    if (id !== undefined && canvas.hasPointerCapture(id)) canvas.releasePointerCapture(id);
  };
  const release = () => {
    if (drag?.kind === "push") endDrag();
    pending = false;
    if (sphere) options.poke?.guide(null);
    sphere = undefined;
    if (pinned) options.poke?.pinned(false);
    pinned = false;
    if (submitted) {
      submitted = false;
      try { setContacts([]); } catch (error) { options.onError(String(error)); }
    }
  };
  const configure = (next: PokeSettings) => {
    const changed = next.radiusFraction !== settings?.radiusFraction || next.strength !== settings.strength;
    settings = next;
    if (!next.enabled && !pinned) release();
    if (sphere && changed) {
      guide();
      if (pinned || drag?.kind === "push") {
        pending = true;
        schedule();
      }
    }
  };
  const flush = () => {
    if (!pending || !sphere || !settings) return;
    pending = false;
    try {
      setContacts([{
        centre: sphere.centre, radius: radius(), push: scale(sphere.direction, settings.strength),
      }]);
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
    const next = bounds && camera()?.stroke(event, bounds, sphere);
    if (!next) {
      release();
      if (pressing) options.onError("Reframe the tree to push branches.");
      return;
    }
    if (next === sphere) return;
    sphere = next;
    guide();
    if (pressing) {
      pending = true;
      schedule();
    }
  };
  const armed = () => settings?.enabled && !leaf && !measuring && !pinned;
  const onPointerDown = (event: PointerEvent): void => {
    if (orbit === null || measuring) return;
    if (event.pointerType === "touch") {
      touches.add(event.pointerId);
      canvas.setPointerCapture(event.pointerId);
      if (touches.size > 1 || multi) {
        multi = true;
        // Both fingers stay captured until their own up/cancel, even outside.
        drag = null;
        if (!pinned) release();
        return;
      }
    }
    if (drag || multi) return;
    const kind = event.shiftKey ? "pan" : armed() && event.button === 0 ? "push" : "turn";
    if (!pinned) release();
    drag = { id: event.pointerId, kind, x: event.clientX, y: event.clientY };
    if (event.pointerType !== "touch") canvas.setPointerCapture(event.pointerId);
    if (kind === "push") {
      options.poke?.started();
      sample(event, true);
    }
  };
  const onPointerMove = (event: PointerEvent): void => {
    if (multi || orbit === null) return;
    if (!drag) {
      if (armed() && event.pointerType !== "touch" && !event.buttons) sample(event, false);
      return;
    }
    if (drag.id !== event.pointerId) return;
    if (drag.kind === "push") return sample(event, true);
    const move = drag.kind === "pan" ? pan : turn;
    look(move(orbit, event.clientX - drag.x, event.clientY - drag.y));
    drag.x = event.clientX;
    drag.y = event.clientY;
  };
  const onPointerUp = (event: PointerEvent): void => {
    touches.delete(event.pointerId);
    if (!touches.size) multi = false;
    if (event.type === "pointercancel" && pinned) release();
    if (drag?.id !== event.pointerId) return;
    if (drag.kind === "push") {
      if (event.type === "pointerup" && settings?.pin && sphere) {
        pinned = true;
        settings = { ...settings, enabled: false };
        options.poke?.pinned(true);
        guide();
      } else release();
    }
    endDrag();
  };
  const leave = () => { if (!drag && !pinned) release(); };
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
    if (drag?.kind === "push" || measuring) return;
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
    poke: options.poke && { configure, release },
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
    frameIfWaiting: () => {
      if (waitingToFrame) frame();
    },
    waiting: () => waitingToFrame,
    frameNext: () => {
      waitingToFrame = true;
    },
    stats: () => renderer.stats(),
    timing: async () => {
      release();
      measuring = true;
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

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
  /** What the renderer drew on its last frame. */
  stats(): FrameStats;
  /** Runs the GPU timing session. The frame loop stands aside for it, so
   *  what is measured is the session's own frames and nothing else. */
  timing(): Promise<TimingReport>;
  dispose(): void;
}

export interface StageOptions {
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
      if (renderer.frame()) schedule();
    } catch (error) {
      options.onError(String(error));
    }
  };
  const schedule = (): void => {
    if (disposed || measuring || handle !== null) return;
    handle = requestAnimationFrame(tick);
  };

  renderer = await createRenderer(canvas, schedule);

  const look = (next: Orbit): void => {
    orbit = next;
    renderer.setCamera({ position: eyeOf(next), target: next.target });
    schedule();
  };

  const frame = (): void => {
    const pose = renderer.hero();
    if (pose === null) return;
    waitingToFrame = false;
    look(orbitOf(pose.position, pose.target));
  };

  schedule();

  let dragging: number | null = null;
  let last: [number, number] = [0, 0];
  const onPointerDown = (event: PointerEvent): void => {
    if (orbit === null) return;
    dragging = event.pointerId;
    last = [event.clientX, event.clientY];
    canvas.setPointerCapture(event.pointerId);
  };
  const onPointerMove = (event: PointerEvent): void => {
    if (dragging !== event.pointerId || orbit === null) return;
    // Shift slides the subject across the picture; a bare drag walks round it.
    const move = event.shiftKey ? pan : turn;
    look(move(orbit, event.clientX - last[0], event.clientY - last[1]));
    last = [event.clientX, event.clientY];
  };
  const onPointerUp = (event: PointerEvent): void => {
    if (dragging !== event.pointerId) return;
    dragging = null;
    canvas.releasePointerCapture(event.pointerId);
  };
  const onWheel = (event: WheelEvent): void => {
    if (orbit === null) return;
    event.preventDefault();
    look(push(orbit, event.deltaY / WHEEL_NOTCH));
  };

  canvas.addEventListener("pointerdown", onPointerDown);
  canvas.addEventListener("pointermove", onPointerMove);
  canvas.addEventListener("pointerup", onPointerUp);
  canvas.addEventListener("pointercancel", onPointerUp);
  canvas.addEventListener("wheel", onWheel, { passive: false });

  return {
    setTree: (family) => {
      const submitted = renderer.setTree(family);
      schedule();
      return submitted;
    },
    beginGrowth: (family) => {
      const growth = renderer.beginGrowth(family);
      return {
        committed: () => growth.committed(),
        horizon: () => growth.horizon(),
        growTo: (age) => growth.growTo(age),
        draw: (at) => {
          const submitted = growth.draw(at);
          schedule();
          return submitted;
        },
        drawUnfolding: (at) => {
          const submitted = growth.drawUnfolding ? growth.drawUnfolding(at) : growth.draw(at);
          schedule();
          return submitted;
        },
        dispose: () => growth.dispose(),
      };
    },
    scene: () => renderer.scene(),
    setScene: (row) => {
      renderer.setScene(row);
      schedule();
    },
    setContacts: (contacts) => {
      renderer.setContacts(contacts);
      schedule();
    },
    setView: (view) => {
      renderer.setView(view);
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
    stats: () => renderer.stats(),
    timing: async () => {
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
      renderer.dispose();
    },
  };
}
